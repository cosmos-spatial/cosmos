mod curve;
pub(crate) mod input;
mod point;
mod result;
pub(crate) mod source;
mod stage;

pub use curve::{GridCurve, GridEdge, GridRegionSide, GridWireSubinterval};
pub use input::GridGeometry;
pub use point::{GridPoint, GridPointSource};
pub use result::{GridComponent, GridExport, GridWalk};

use crate::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_region_boundary_checker::GridArithmetic;
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::mem::size_of;

const LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// 两轴共用正整纳米格距，格号相对显式的二维原点。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grid {
    origin_nm: [i64; 2],
    pitch_nm: u32,
}

impl Grid {
    /// 创建平台网格。零格距返回 ContractMismatch。
    pub fn new(origin_nm: [i64; 2], pitch_nm: u32) -> Result<Self> {
        if pitch_nm == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        Ok(Self { origin_nm, pitch_nm })
    }

    /// 使用零原点与 1 nm 格距。
    pub const fn nanometer() -> Self { Self { origin_nm: [0; 2], pitch_nm: 1 } }
    pub const fn origin_nm(self) -> [i64; 2] { self.origin_nm }
    pub const fn pitch_nm(self) -> u32 { self.pitch_nm }

    /// 将一个精确行程点显式转换为最近格号。正负半格取偶数格号。
    pub fn clearance_indices(self, point: crate::ClearancePoint) -> Result<[i64; 2]> {
        self.clearance_indices_with_cancel(point, CancellationToken::empty())
    }

    /// @brief 单点平台转换。位置与阈值仍由原始精确行程解释。
    /// @post 格号或格点坐标超出 i64 返回 CoordinateOutOfRange。错误或取消不交付部分坐标。
    /// @complexity 每轴最多 35 次半格比较，独占受控数值区，不按格数申请。
    pub fn clearance_indices_with_cancel(
        self, point: crate::ClearancePoint, cancel: CancellationToken<'_>,
    ) -> Result<[i64; 2]> {
        let outer = size_of::<(
            [Self; 4], [crate::ClearancePoint; 4], [CancellationToken<'_>; 4], [Result<[i64; 2]>; 4],
        )>() as u64;
        cosmos_region_boundary_checker::clearance_grid_indices(
            point, self.origin_nm, self.pitch_nm, cancel, outer,
        )
    }

    /// 将有限最近足点显式转换为两轴格号，半格取偶。
    pub fn clearance_foot_indices(self, foot: crate::ClearanceFoot) -> Result<[i64; 2]> {
        self.clearance_foot_indices_with_cancel(foot, CancellationToken::empty())
    }

    /// @brief 按真实足点计算最近格号，完成独立的半格检查后返回。
    /// @post 格号或格点坐标超出 i64 返回 CoordinateOutOfRange，不交付部分结果。
    /// @complexity 每轴至多 35 次比较，单调用复用一份独占数值区。
    pub fn clearance_foot_indices_with_cancel(
        self, foot: crate::ClearanceFoot, cancel: CancellationToken<'_>,
    ) -> Result<[i64; 2]> {
        let outer = size_of::<(
            [Self; 4], [crate::ClearanceFoot; 4], [CancellationToken<'_>; 4], [Result<[i64; 2]>; 4],
        )>() as u64;
        cosmos_region_boundary_checker::clearance_foot_grid_indices(
            foot, self.origin_nm, self.pitch_nm, cancel, outer,
        )
    }

    /// 将任意格号解释为整纳米坐标。坐标超出 i64 时返回 CoordinateOutOfRange。
    pub fn position_nm(self, indices: [i64; 2]) -> Result<[i64; 2]> {
        let convert = |axis: usize| i64::try_from(i128::from(self.origin_nm[axis])
            + i128::from(indices[axis]) * i128::from(self.pitch_nm))
            .map_err(|_| Error::new(ErrorCode::CoordinateOutOfRange));
        Ok([convert(0)?, convert(1)?])
    }
}

/// @brief 从一份已发布几何独立导出供平台读取的自持格点与定向曲线记录。
/// @post 保留真实来源，以及源存在的游走和分量关系。格点重合保留全部出现和精确同点组。
/// 半格舍入到偶数格号。边端塌缩、圆弧不相容由对应边记录报告。
/// @complexity N 为点出现数、S 为其余记录数，排序和读取 O(N log(N+1)+S)。线集有
/// F 次源片段出现、C 条原轮廓，来源查询另用 O(F log(C+1))。算术按实际幅值和根域计，
/// 记录空间 O(N+S)。量化不影响源几何或后续精确运算。
pub fn export_grid(grid: Grid, source: GridGeometry<'_>) -> Result<GridExport> {
    export_grid_with_cancel(grid, source, CancellationToken::empty())
}

/// @brief 可取消的平台网格导出。费用包含输入载荷、所有暂存和结果。
/// @post 超范围、容量、预算、实际分配失败及取消均无部分结果。
/// @thread_safety 源只读，每次调用独占受控工作区。最后一次取消观察发生于暂存退账后。
pub fn export_grid_with_cancel(
    grid: Grid, source: GridGeometry<'_>, cancel: CancellationToken<'_>,
) -> Result<GridExport> {
    export_with_outer_control(grid, source, cancel, 0)
}

/// 网格语义与原入口相同，额外费用计入同一账目。
pub(crate) fn export_with_outer_control(
    grid: Grid, source: GridGeometry<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<GridExport> {
    observe(cancel)?;
    let borrowed = source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity)?;
    let fixed = stage::control_bytes()
        .checked_add(GridArithmetic::control_bytes())
        .and_then(|cost| cost.checked_add(resource_entry_control_cost::<u64>().ok()?))
        .and_then(|cost| cost.checked_add(shared_result_control_cost::<u64>().ok()?))
        .and_then(|cost| cost.checked_add(outer))
        .ok_or_else(capacity)?;
    let ledger = ResourceLedger::new(borrowed, fixed, LIMIT, LIMIT)?;
    let result = stage::prepare(grid, source, cancel, &ledger).and_then(|(prepared, layout)| {
        observe(cancel)?;
        let Some(prepared) = prepared else {
            ledger.seal()?;
            return Ok(GridExport::new(grid, None, layout));
        };
        let words = prepared.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(GridExport::new(grid, Some(words), layout))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn inconsistent() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
