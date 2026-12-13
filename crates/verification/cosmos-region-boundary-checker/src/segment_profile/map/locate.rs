//! 利用已签发事件参数严格递增的前件，按相邻两端独立核验二分结果。

use super::{location::ClearanceLocation, path::Path, result::{ClearanceEvent, ClearanceMap}};
use super::super::{ClearanceParameter, entry};
use crate::arc_profile::{self, ArcClearanceParameter};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_region_boundary::{arc_profile as arc, clearance_location, segment_profile as line};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 只适配已验证的两类坐标。不得经公开 compare 再建一份独立的账目。
pub trait Coordinate: Copy {
    fn controls(outer: u64) -> Result<u64>;
    fn words() -> Result<usize>;
    fn compare_in(self, other: Self, words: &mut [u32], cancel: CancellationToken<'_>) -> Result<Ordering>;
}

impl Coordinate for ClearanceParameter {
    fn controls(outer: u64) -> Result<u64> { entry::controls(outer) }
    fn words() -> Result<usize> { line::Exact::words() }
    fn compare_in(self, other: Self, words: &mut [u32], cancel: CancellationToken<'_>) -> Result<Ordering> {
        line::Exact::new(words, cancel).compare(self.0, other.0)
    }
}

impl Coordinate for ArcClearanceParameter {
    fn controls(outer: u64) -> Result<u64> { arc_profile::controls(outer) }
    fn words() -> Result<usize> { arc::Exact::words() }
    fn compare_in(self, other: Self, words: &mut [u32], cancel: CancellationToken<'_>) -> Result<Ordering> {
        match self.chart.cmp(&other.chart) {
            Equal => arc::Exact::new(words, cancel).compare(self.root, other.root),
            other => Ok(other),
        }
    }
}

impl<S: Path> ClearanceMap<S> {
    /// 按精确行程坐标定位。已有分段、可行区间和有理坐标均可用，参数本身不标识来源。
    pub fn locate(&self, parameter: S::Parameter) -> Result<ClearanceLocation<'_, S>> {
        self.locate_with_cancel(parameter, CancellationToken::empty())
    }

    /// @brief 查询所给坐标处的事件或开区间。按本图方向和图号解释，弧上 t 为图内半角正切。
    /// @pre 将所给数值应用于本路径。域外返回输入错误，不将坐标夹到端点。
    /// @post 返回值借用本图。数值、预算、取消或检查失败不交付候选。
    /// @complexity H 个事件，O(log(H+1)) 次精确比较，一份受控字区，不展开来源。
    /// @thread_safety 同步只读借用，不保留比较暂存。提交前复查取消。
    pub fn locate_with_cancel(
        &self, parameter: S::Parameter, cancel: CancellationToken<'_>,
    ) -> Result<ClearanceLocation<'_, S>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let memory = borrowed(self, cancel)?;
        let extra = size_of::<(
            [Result<ClearanceLocation<'_, S>>; 6], [ClearanceEvent<'_, S::Parameter>; 8],
            [S::Parameter; 12], [usize; 48], [Error; 12], [CancellationToken<'_>; 12],
        )>() as u64;
        let outer = extra.checked_add(shared_query_control_cost::<u64>()?).ok_or_else(capacity_error)?;
        let fixed = S::Parameter::controls(outer)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = ResourceLedger::new(memory, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        let result = position(self, parameter, &ledger, cancel);
        ledger.seal()?;
        let value = result?;
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(value)
    }
}

pub(super) fn borrowed<S: Path>(map: &ClearanceMap<S>, cancel: CancellationToken<'_>) -> Result<u64> {
    let bytes = size_of_val(map).checked_add(cancel.borrowed_state_bytes()).ok_or_else(capacity_error)?;
    map.cost().result_allocation_bytes.checked_add(bytes as u64).ok_or_else(capacity_error)
}

fn position<'m, S: Path>(
    map: &'m ClearanceMap<S>, parameter: S::Parameter, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<ClearanceLocation<'m, S>> {
    let mut space = BudgetedScratch::try_allocate_filled(ledger, S::Parameter::words()?, 0u32, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    position_in(map, parameter, space.as_mut_slice(), cancel)
}

/// 在外层已计量原图、共享读取控制与参数比较字区的前提下，返回同图的已验位置。
/// 首尾域检查先于候选生成，坐标按来参保存，暂存行号不离开调用。
pub(in crate::segment_profile) fn position_in<'m, S: Path>(
    map: &'m ClearanceMap<S>, parameter: S::Parameter, words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<ClearanceLocation<'m, S>> {
    let mut compare = |i| {
        let event = map.get(i).ok_or_else(rejected)?;
        event.parameter().compare_in(parameter, words, cancel)
    };
    // 域由本次已发布图的实际端点确定。二分的错误不能变成调用者的输入错误。
    let input = ErrorStage::InputValidation;
    observe_at(cancel, input)?;
    let last = map.len().checked_sub(1).ok_or_else(rejected)?;
    if compare(0).map_err(cancel_at(input))? == Greater || compare(last).map_err(cancel_at(input))? == Less {
        return Err(Error { code: ErrorCode::ContractMismatch, stage: Some(input), input_index: None });
    }
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel, stage)?;
    let (index, event) = clearance_location::locate(map.len(), &mut compare, cancel).map_err(cancel_at(stage))?;
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    verify(map.len(), index, event, compare).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    Ok(ClearanceLocation { map, parameter, index, event })
}

/// 单点相等，或恰为相邻两点严格夹持。已知整图严格递增，无须重做搜索。
pub(super) fn verify(
    groups: usize, index: usize, event: bool, mut compare: impl FnMut(usize) -> Result<Ordering>,
) -> Result<()> {
    require(index < groups)?;
    if event { return require(compare(index)? == Equal); }
    let next = index.checked_add(1).ok_or_else(rejected)?;
    require(next < groups && compare(index)? == Less && compare(next)? == Greater)
}
