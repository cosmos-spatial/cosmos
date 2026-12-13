//! 以原始支撑和直径逐项查询。复用圆端直段的返回类型与四种间距结果。
use super::{CancellationToken, RegionConnectivity, Result, size_of};
use crate::RoundSupport;
use cosmos_region_boundary_checker::PublishedRegionConnectivity;
pub use cosmos_region_boundary_checker::{
    RegionRoundSegmentPlacements as RegionRoundSupportPlacements,
    RegionRoundSegmentTrace as RegionRoundSupportTrace,
    RegionRoundSegmentGaps as RegionRoundSupportGaps,
    RoundSegmentPlacement as RoundSupportPlacement,
    RoundSegmentBoundaryHit as RoundSupportBoundaryHit,
};

pub use cosmos_region_boundary_checker::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};

impl RegionConnectivity<'_> {
    /// @brief 按各项原序列出到目标真边界净距不超过 limit_nm 的每条原边及其间距。
    /// @pre 整纳米限值含等号，零径为空材料且仍校验。原号仅在当前查询有效。
    /// @post 按边号递增。同一原边只列一次，零限值等价于追溯。原项分类不随限值改变。
    /// @complexity N 项及片、K 对扩大闭盒候选、H 次命中，除定位与精确位长外，
    /// O((N+K) log(N+1)+K log(limit_nm+2)+H log(H+1))，稠密最坏二次对。
    /// @thread_safety 同步只读，结果借用本次查询。核验、容量或取消失败无部分输出。
    pub fn round_support_boundary_clearances(
        &self, supports:&[RoundSupport], limit_nm:u32,
    ) -> Result<RegionRoundSupportClearances<'_>> {
        self.round_support_boundary_clearances_with_cancel(supports,limit_nm,CancellationToken::empty())
    }

    /// 可取消版。提交之前再次观察取消，结果可在释放原始输入切片后使用。
    pub fn round_support_boundary_clearances_with_cancel(
        &self, supports:&[RoundSupport], limit_nm:u32, cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSupportClearances<'_>> {
        let outer = size_of::<(
            [&[RoundSupport];4], [Result<RegionRoundSupportClearances<'_>>;3], [CancellationToken<'_>;3], [u32;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.published().round_support_boundary_clearances(supports,limit_nm,cancel,outer as u64)
    }

    /// @brief 批量量测完整闭圆端材料到材料真边界的距离，含孔壁。
    /// @pre limit_nm 是显式整纳米上限，可为零。各项支撑均须有效，包括零直径。
    /// @post 按原序返回确值、相邻整数之间的开区间、超限或无点对。相遇时距离为零。
    /// 原始分类及首尾位置由 placements() 给出。释放输入数组后结果仍随查询可读。
    /// @complexity N 个请求与单调片，K 对扩大闭盒候选，O((N+K) log(N+1)+K log(limit_nm+2))。
    /// 另计端点命中与精确位长，稠密相遇可能二次。
    /// @thread_safety 同步只读，容量、预算、取消和核验失败不交付部分结果。
    pub fn round_support_boundary_gaps(
        &self, supports:&[RoundSupport], limit_nm:u32,
    ) -> Result<RegionRoundSupportGaps<'_>> {
        self.round_support_boundary_gaps_with_cancel(supports,limit_nm,CancellationToken::empty())
    }

    /// 可取消版，清理暂存后再观察最终移交取消。
    pub fn round_support_boundary_gaps_with_cancel(
        &self, supports:&[RoundSupport], limit_nm:u32, cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSupportGaps<'_>> {
        self.round_gaps_with_outer(supports, limit_nm, cancel, 0)
    }

    /// 原材料、有效支撑、目录及取消状态由同次间距计算计量，目录外壳的余量另计。
    pub(crate) fn round_gaps_with_outer(
        &self, supports: &[RoundSupport], limit_nm: u32, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<RegionRoundSupportGaps<'_>> {
        let local = size_of::<(
            [&[RoundSupport];4], [Result<RegionRoundSupportGaps<'_>>;3], [CancellationToken<'_>;3], [u32;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        let fixed = crate::bridge::with_control(outer, local)?;
        self.published().round_support_boundary_gaps(supports,limit_nm,cancel,fixed)
    }

    /// @brief 逐项判定每项异宽材料相对目标的位置，保留首尾参考点归属。
    /// @pre 点、闭直段、有向圆弧、整圆可混用。零径为空材料。首错保留原序位置。
    /// @post 按原序给出分类，点和整圆两端同取该点或 through，反向只交换首尾。结果借用查询，可先释放输入数组。
    /// @complexity N 为查询及单调片总数，K 为异组闭盒候选数。O((N+K) log(N+1))，
    /// 另计精确位长及端点命中。密集相遇可二次，圆弧用整支撑圆的闭盒。
    /// @thread_safety 同步只读。容量、预算、取消或核验失败不交付部分结果。
    pub fn classify_round_supports(&self, supports:&[RoundSupport]) -> Result<RegionRoundSupportPlacements<'_>> {
        self.classify_round_supports_with_cancel(supports,CancellationToken::empty())
    }

    /// 可取消版。最终移交前再次检查取消。
    pub fn classify_round_supports_with_cancel(
        &self, supports:&[RoundSupport], cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSupportPlacements<'_>> {
        let outer = size_of::<(
            [&[RoundSupport];4], [Result<RegionRoundSupportPlacements<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.published().classify_round_supports(supports,cancel,outer as u64)
    }

    /// @brief 逐项列出进入圆端材料或只与其边界接触的全部真边，保留两侧分量。
    /// @post 同一原边只列一次，进入优先。零径、空目标和未命中均为空行。
    /// @complexity 在整项分类之外，H 次命中另需 O(H log(H+1)) 排序和线性暂存。
    /// @thread_safety 同步只读。结果借用当前查询，失败不交付部分结果。
    pub fn trace_round_supports(&self, supports:&[RoundSupport]) -> Result<RegionRoundSupportTrace<'_>> {
        self.trace_round_supports_with_cancel(supports,CancellationToken::empty())
    }

    /// 可取消版。分类、两端位置与原边表一并交付。
    pub fn trace_round_supports_with_cancel(
        &self, supports:&[RoundSupport], cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSupportTrace<'_>> {
        let outer = size_of::<(
            [&[RoundSupport];4], [Result<RegionRoundSupportTrace<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.published().trace_round_supports(supports,cancel,outer as u64)
    }
}
