use super::{CompleteEventMerge, FragmentCandidates};
use crate::{
    CircleAxisWidths, EventMergeCapacity, EventMergeStorage, FragmentPairCapacity,
    FragmentPairWidths, PrimitiveFragment, RationalCircleInput,
    event_merge::{bound_event_merge_capacity, support_point_bits},
    overlap_preflight::observe,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::QuadraticComparisonCapacity;
use core::{mem::size_of, num::NonZeroU64};

/// 完整候选专用的归并计划。规划和执行共享同一不可变原片和候选对借用。
/// 布局可供调用方计账，内部位宽许可只能用于本计划绑定的输入。
pub struct BoundEventMergePlan<'b, 'p, 'a, 'n, 'd> {
    candidates: FragmentCandidates<'b, 'p, 'a, 'n, 'd>,
    capacity: EventMergeCapacity,
    point_bits: u64,
}

impl<'b, 'p, 'a, 'n, 'd> FragmentCandidates<'b, 'p, 'a, 'n, 'd> {
    /// @brief 规划同批完整候选的事件归并。
    /// @pre 已按本批原片核验 H/E，并生成完整闭盒候选。
    /// @post 原载体和原端点继续使用 H/E，根轴构造继续使用原根轴许可。可选的约分轴界
    /// 仅收紧下游线圆。跨对点序及切分覆盖所有可达过滤位宽与原始输入。
    /// @complexity N 为原片出现数，O(N) 次原片读取，固定控制，无分配或候选对重扫。
    /// @note 无候选时仍为所有原端点与圆参数预备比较。上界算术受检，取消及容量错误原传。
    pub fn plan_complete_event_merge(
        self,
        cancel: CancellationToken<'_>,
    ) -> Result<BoundEventMergePlan<'b, 'p, 'a, 'n, 'd>> {
        observe(cancel)?;
        let mut circles = CircleAxisWidths::default();
        for contour in self.original.contours() {
            observe(cancel)?;
            for fragment in contour.fragments {
                observe(cancel)?;
                if let PrimitiveFragment::Arc { circle, .. } = fragment {
                    circles.include(*circle);
                }
            }
        }
        let limits = self.original.limits();
        let widths = FragmentPairWidths::new(limits[0], limits[1]).with_reduced_circle_axis(circles.bound());
        let point_bits = support_point_bits(limits)?;
        let capacity = bound_event_merge_capacity(
            self.original.count(), self.pairs.len(), &widths, circles.has_circle(),
        )?;
        observe(cancel)?;
        Ok(BoundEventMergePlan { candidates: self, capacity, point_bits })
    }
}

impl<'b, 'a, 'n, 'd> BoundEventMergePlan<'b, '_, 'a, 'n, 'd> {
    /// 规划过程中与外层计划及其返回槽同时活跃的固定控制。
    pub fn planning_control_bytes() -> usize {
        let scan = size_of::<(
            CircleAxisWidths, RationalCircleInput<'_, '_, '_>,
            [&[PrimitiveFragment<'_, '_, '_>]; 2], [u64; 14], [Option<NonZeroU64>; 2],
        )>();
        let layouts = size_of::<(
            [FragmentPairWidths; 2], [Option<FragmentPairCapacity>; 3],
            Option<QuadraticComparisonCapacity>, Result<Option<FragmentPairCapacity>>,
            [usize; 8], [u64; 3],
        )>();
        // 原片迭代结束后才装配布局，两个临时阶段取峰值。
        scan.max(layouts)
    }

    pub fn source_slots(&self) -> usize { self.capacity.source_slots() }
    pub fn point_slots(&self) -> usize { self.capacity.point_slots() }
    pub fn order_slots(&self) -> usize { self.capacity.order_slots() }
    pub fn cut_slots(&self) -> usize { self.capacity.cut_slots() }
    pub fn edge_slots(&self) -> usize { self.capacity.edge_slots() }

    /// 先后复用同一片独占工作区的最大需求。
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.capacity.workspace_layout() }

    /// 对数乘最大单对输出的上界。执行仅为异载体对切取各自所需区间。
    pub fn pair_amplitudes_layout(&self) -> BufferLayout<u32> { self.capacity.pair_amplitudes_layout() }

    /// @brief 使用本计划的同批候选和容量归并完整事件，保留规范支撑所需的旧位许可。
    /// @pre 提供独占且已初始化的暂存及实际覆盖槽。点和开边来源按实际用量检查。
    /// @post 结果只借原片和归并存储，候选和临时工作区可结束借用。
    /// 真实片对类型、规范载体分量和实际槽长仍由求交核验，取消和错误按通用归并原传。
    /// @complexity 与通用事件归并相同。
    pub fn merge<'s, 'w, 'o>(
        self,
        storage: EventMergeStorage<'s, 'w, 'o, 'a, 'n, 'd>,
        cancel: CancellationToken<'_>,
    ) -> Result<CompleteEventMerge<'s, 'o, 'a, 'n, 'd>>
    where
        'b: 's,
    {
        self.candidates.merge_with_plan(storage, &self.capacity, self.point_bits, cancel)
    }
}
