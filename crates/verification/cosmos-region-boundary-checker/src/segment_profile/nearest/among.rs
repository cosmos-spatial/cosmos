//! 整条直段到目标切片的全部全局最近来源。仅冻结原号，按需显式解码位置。

use super::{SegmentNearestPositions, entry, ranking::Ranking, super::{ClearanceSupport,sources}};
use crate::error::{capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::Query;
use cosmos_runtime::{ResourceLedger,resource_entry_control_cost};

/// 全部最近目标原号。保留同一源段，借用原始目标切片，不合并重复项。
pub type SegmentNearestSources<'a> = sources::Sources<'a,[Point; 2]>;

impl SegmentNearestSources<'_> {
    /// 对第 index 个获胜项显式求全部最近位置。越界返回 None。
    pub fn positions(&self, index: usize) -> Result<Option<SegmentNearestPositions>> {
        self.positions_with_cancel(index,CancellationToken::empty())
    }

    /// @brief 在相同的源、方向和原支撑上解码单对全部最近位置，可脱离批结果保存。
    /// @post 重新核验单对。失败或取消不交付，已发布的原号表不变。
    /// @complexity O(1) 次精确运算，独占单对工作区，计入借用的切片、冻结表和控制。
    pub fn positions_with_cancel(
        &self, index: usize, cancel: CancellationToken<'_>,
    ) -> Result<Option<SegmentNearestPositions>> {
        let Some((target,bytes)) = self.selection(index,cancel)? else { return Ok(None); };
        let query = Query::from_support(self.source(),target,0)?;
        let outer = size_of::<(
            [Result<Option<SegmentNearestPositions>>; 4], [ClearanceSupport; 4],
            [CancellationToken<'_>; 4], [usize; 16],
        )>() as u64;
        let ledger = ResourceLedger::new(bytes,entry::controls(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
        entry::run(query,&ledger,cancel,|| {}).map(Some)
    }
}

/// @brief 在同一原始行程上核验全部最近来源。空批无值，其余保持真实原下标。
/// @pre outer 计入 SDK 存活控制，借用输入在返回结果存续期不变。
/// @post 取消、输入、预算与核验错误无部分交付，按项求解留给显式的 positions 查询。
/// @complexity 输入校验后排名与核验各扫描 N 项，另复制 K 个获胜原号，非空时跨来源比较至多 2(N−1) 次。
pub fn publish_segment_nearest_among<'a>(
    source: [Point; 2], targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<SegmentNearestSources<'a>>> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let count = u32::try_from(targets.len()).map_err(|_| capacity_error())?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let bytes = sources::borrowed(targets,cancel)?;
    let ledger = ResourceLedger::new(bytes,controls(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    publish(source,targets,count,&ledger,cancel,|| {})
}

pub(super) fn publish<'a>(
    source: [Point; 2], targets: &'a [ClearanceSupport], count: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<SegmentNearestSources<'a>>> {
    sources::publish::<Ranking<'_, '_, '_>>(source,targets,count,ledger,cancel,before_commit)
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 批查询同时保留阈值和距离两个字区，承接单对费用后另计其中一个入口。
    let fixed = entry::controls(outer)?.checked_add(resource_entry_control_cost::<u32>()?)
        .ok_or_else(capacity_error)?;
    sources::controls::<Ranking<'_, '_, '_>>(fixed)
}
