//! 同一目标上的异宽材料、端点及附近原片。编号只在本次查询中有效。
use crate::{
    CancellationToken, RegionComponentLocation, RegionPieceComponents, RegionRef, Result,
    RoundSupport, RoundSupportBoundaryClearance, RoundSupportPlacement,
};
use core::mem::size_of;
use cosmos_region_boundary_checker::{PublishedRoundBoundaryReport, published_round_boundary_report};

/// 已核的整批限距结果。保留目标的逐片归属和原序支撑参考点，不保存输入几何或坐标。
pub struct RoundBoundaryReport(pub(crate) PublishedRoundBoundaryReport);

impl RoundBoundaryReport {
    /// 包含零径和重复项。
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn limit_nm(&self) -> u32 { self.0.limit_nm() }
    pub fn piece_count(&self) -> usize { self.0.endpoints().piece_count() }
    pub fn interior_count(&self) -> usize { self.0.endpoints().interior_count() }
    pub fn closed_count(&self) -> usize { self.0.endpoints().closed_count() }
    pub fn hole_count(&self) -> usize { self.0.endpoints().hole_count() }

    /// 按目标原始规范片号读两侧分量。
    pub fn piece(&self, p: usize) -> Option<RegionPieceComponents> { self.0.endpoints().piece(p) }
    /// 原始起点归属。点取自身，整圆周取 through。
    pub fn start(&self, i: usize) -> Option<RegionComponentLocation<'_>> {
        self.0.endpoints().get(i.checked_mul(2)?)
    }
    /// 原始终点归属。点和整圆周均与起点相同。
    pub fn end(&self, i: usize) -> Option<RegionComponentLocation<'_>> {
        self.0.endpoints().get(i.checked_mul(2)?.checked_add(1)?)
    }
    /// 完整加宽形状相对目标的位置，独立于间距上限。
    pub fn placement(&self, i: usize) -> Option<RoundSupportPlacement> { self.0.placement(i) }
    /// 该项距离上限内的原片数。零径、空目标和全部超限时均为零。
    pub fn hit_count(&self, i: usize) -> Option<usize> { self.0.hit_count(i) }
    /// 按原序项号和行内位置读取原片号、两侧分量、间距和进入标志。越界返回 None。
    pub fn hit(&self, i: usize, k: usize) -> Option<RoundSupportBoundaryClearance> { self.0.hit(i,k) }
}

/// @brief 对同一普通或代数目标一次列出异宽支撑的所有限距原片、整项分类和参考点。
/// @pre 目标与支撑同坐标系，显式整纳米限值含等号。每项独立，零径仍校验支撑。
/// @post 同一原片只列本片最小间距。按片号递增，同一开区间不能判等距。空批保留目录。
/// 输出独立于输入。错误与取消均无部分报告。逐条读取 O(1)，边界命中列仅借自本报告。
/// @complexity 一次单侧连通与一次批量限距，另计闭盒候选、阈值二分、命中排序、
/// 参考点定位和精确位长，稠密时可二次。移交不复制表。
/// @thread_safety 同步调用，输入只读，工作区私有。
pub fn trace_round_boundary<'a>(
    region: impl Into<RegionRef<'a>>, items: &[RoundSupport], limit_nm: u32,
) -> Result<RoundBoundaryReport> {
    trace_round_boundary_with_cancel(region, items, limit_nm, CancellationToken::empty())
}

/// 可取消版。最终交付前再次观察取消。
pub fn trace_round_boundary_with_cancel<'a>(
    region: impl Into<RegionRef<'a>>, items: &[RoundSupport], limit_nm: u32, cancel: CancellationToken<'_>,
) -> Result<RoundBoundaryReport> {
    with_outer(region.into(), items, limit_nm, cancel, 0)
}

pub(crate) fn with_outer(
    region: RegionRef<'_>, items: &[RoundSupport], limit_nm: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundBoundaryReport> {
    let fixed = crate::bridge::with_control(outer, size_of::<(
        [RegionRef<'_>; 4], [&[RoundSupport]; 4], [CancellationToken<'_>; 4], [usize; 8],
        [Result<RoundBoundaryReport>; 3], [Result<PublishedRoundBoundaryReport>; 3],
    )>())?;
    published_round_boundary_report(region.published(), items, limit_nm, cancel, fixed).map(RoundBoundaryReport)
}
