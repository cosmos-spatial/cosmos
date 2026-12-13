use super::{CancellationToken, PublishedRegionRef, RegionRef, Result, size_of};
use cosmos_region_boundary_checker::{PublishedRegionConnectivity, published_region_connectivity};
pub use cosmos_region_boundary_checker::RegionPieceComponents;

/// 当前已发布材料的开分量、闭分量和孔。结果借用本次输入，编号限本次查询使用。
pub struct RegionConnectivity<'a> {
    input: RegionRef<'a>,
    index: PublishedRegionConnectivity<'a>,
}

impl<'a> RegionConnectivity<'a> {
    /// 原输入。普通区域按 edge 编号，代数区域按 boundary_piece 编号。
    pub fn input(&self) -> RegionRef<'a> { self.input }
    pub(super) fn published(&self) -> &PublishedRegionConnectivity<'a> { &self.index }
    pub fn piece_count(&self) -> usize { self.index.piece_count() }
    /// 材料内部的连通分量数。单点接触不连通两个开分量。
    pub fn interior_count(&self) -> usize { self.index.interior_count() }
    /// 闭材料的连通分量数，包含点接触。
    pub fn closed_count(&self) -> usize { self.index.closed_count() }
    /// 全部有界补集分量数，不计唯一的无界外部。
    pub fn hole_count(&self) -> usize { self.index.hole_count() }

    /// O(1) 读取有向边的归属。越界返回 None，不查询或分配新几何。
    pub fn piece(&self, index: usize) -> Option<RegionPieceComponents> { self.index.piece(index) }
}

/// @brief 在精确平面内查询已发布材料的连通性和逐边归属。
/// @post 三列各按本次输入的边序首次出现分配局部编号。空材料只有无界外部。
/// @complexity 一次单侧排列，另按实际骨架闭盒相遇、射线候选与数值位长计费。
/// @thread_safety 同步只读。工作集、容量和核验错误不会交付部分分量。
pub fn region_connectivity<'a>(input: impl Into<RegionRef<'a>>) -> Result<RegionConnectivity<'a>> {
    region_connectivity_with_cancel(input,CancellationToken::empty())
}

/// 可取消版。提交前取消与计算失败都不返回目录。
pub fn region_connectivity_with_cancel<'a>(
    input: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
) -> Result<RegionConnectivity<'a>> {
    with_outer(input.into(), cancel, 0)
}

/// outer 含上层控制及并存的其他输入。原区域和取消状态交由连通查询计量。
pub(crate) fn with_outer<'a>(
    input: RegionRef<'a>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionConnectivity<'a>> {
    let local = size_of::<(
        [RegionRef<'_>; 5], [PublishedRegionRef<'_>; 3], [CancellationToken<'_>; 3],
        [Result<RegionConnectivity<'_>>; 4], [Result<PublishedRegionConnectivity<'_>>; 2], u64,
    )>();
    let fixed = crate::bridge::with_control(outer, local)?;
    let index = published_region_connectivity(input.published(),cancel,fixed)?;
    Ok(RegionConnectivity { input,index })
}

pub use cosmos_region_boundary_checker::RegionSelection;
use crate::AlgebraicRegion;

impl RegionConnectivity<'_> {
    /// @brief 按本次分量编号提取闭材料或填孔。空提取返回空集，空填孔保留原集合。
    /// @pre 内部及闭材料号从 0 开始，孔号从 1 开始。孔号 0 返回 ContractMismatch，
    /// 其余越界返回 ResultIndexOutOfRange，input_index 为原列表中首个非法位置。
    /// @post 返回独立的精确代数区域，原查询、输入及请求列表均可在调用后释放。
    /// @complexity 一次单侧排列和结果规范化，另按列表、原子和分量线性处理。
    /// @thread_safety 同步只读。取消、容量、预算和核验失败时无部分交付。
    pub fn select(&self, selection: RegionSelection<'_>) -> Result<AlgebraicRegion> {
        self.select_with_cancel(selection,CancellationToken::empty())
    }

    /// 先观察取消再检查请求编号，最后在移交结果之前观察取消。
    pub fn select_with_cancel(
        &self, selection: RegionSelection<'_>, cancel: CancellationToken<'_>,
    ) -> Result<AlgebraicRegion> {
        let outer = size_of::<(
            [RegionSelection<'_>;4], [Result<AlgebraicRegion>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.select(selection,cancel,outer as u64).map(AlgebraicRegion)
    }
}

pub use cosmos_region_boundary_checker::{DiskBoundaryHit, RegionDiskTrace};
pub use cosmos_region_boundary_checker::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use cosmos_region_boundary_checker::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use cosmos_region_boundary_checker::{DiskBoundaryGap, RegionDiskGaps};
pub use cosmos_region_boundary_checker::{BoundaryGap, RegionRoundSegmentGaps};
pub use cosmos_region_boundary_checker::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations};
use crate::Point;

impl RegionConnectivity<'_> {
    /// @brief 给出一批 P0 点的内部分量、补集分量或全部命中边。
    /// @post 重复点按请求顺序分别返回。边号和分量号对应当前查询。
    /// @complexity N 为单调片和查询点数之和，K 为异组闭盒候选数。
    /// 时间 O((N+K) log(N+1))，另计精确位长及真实命中。工作区只在本次调用内使用。
    /// @thread_safety 同步只读。结果借用本查询，调用后可释放点切片。
    pub fn locate_batch(&self, points:&[Point]) -> Result<RegionComponentLocations<'_>> {
        self.locate_batch_with_cancel(points,CancellationToken::empty())
    }

    /// 可取消的分量定位。容量不足、取消或核验失败时不返回部分结果。
    pub fn locate_batch_with_cancel(
        &self, points:&[Point], cancel:CancellationToken<'_>,
    ) -> Result<RegionComponentLocations<'_>> {
        let outer = size_of::<(
            [&[Point];4], [Result<RegionComponentLocations<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.locate_batch(points,cancel,outer as u64)
    }
}

use crate::Disk;

impl RegionConnectivity<'_> {
    /// @brief 批量量测闭圆盘到材料真边界的间距，同时保留整盘分类和中心位置。
    /// @pre limit_nm 为显式搜索上限，可为零。直径为零或材料为空时无点对。
    /// @post 输出整数确值、相邻整数间的开区间或严格超限。盘与边界相遇时距离为零。
    /// 严格包覆时这个距离给出内侧径向余量，分离时给出外侧间隙。
    /// @complexity N 为盘及单调片总数，K 为上限外扩的异组闭盒候选数。
    /// O((N+K) log(N+1)+K log(limit_nm+2))，另计精确位长。稠密相遇可二次。
    /// @thread_safety 同步只读。结果借用查询，可先释放盘切片。失败不交付部分结果。
    pub fn disk_boundary_gaps(&self, disks:&[Disk], limit_nm:u32) -> Result<RegionDiskGaps<'_>> {
        self.disk_boundary_gaps_with_cancel(disks,limit_nm,CancellationToken::empty())
    }

    /// 可取消版。容量、预算或核验失败原样返回，移交前再次检查取消。
    pub fn disk_boundary_gaps_with_cancel(
        &self, disks:&[Disk], limit_nm:u32, cancel:CancellationToken<'_>,
    ) -> Result<RegionDiskGaps<'_>> {
        let outer = size_of::<(
            [&[Disk];4], [Result<RegionDiskGaps<'_>>;3], [CancellationToken<'_>;3], [u32;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.disk_boundary_gaps(disks,limit_nm,cancel,outer as u64)
    }

    /// @brief 按圆盘列出全部相遇的材料真边界，并区分侵入与仅接触。
    /// @pre 同 classify_disks。零直径不命中原边，仍可读圆心。
    /// @post 分量、原边号及圆心均绑定本次查询。不同原边在共同端点上分别列出。
    /// @complexity 在整盘分类之外，H 次单调片命中附加 O(H log(H+1)) 排序，
    /// 存储线性于盘数和实际命中数。稠密相遇可二次，精确位长另计。
    /// @thread_safety 同步只读。可先释放圆盘数组，失败无部分交付。
    pub fn trace_disks(&self, disks:&[Disk]) -> Result<RegionDiskTrace<'_>> {
        self.trace_disks_with_cancel(disks,CancellationToken::empty())
    }

    /// 可取消版。整盘分类、圆心位置及原边追溯一并移交。
    pub fn trace_disks_with_cancel(
        &self, disks:&[Disk], cancel:CancellationToken<'_>,
    ) -> Result<RegionDiskTrace<'_>> {
        let outer = size_of::<(
            [&[Disk];4], [Result<RegionDiskTrace<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.trace_disks(disks,cancel,outer as u64)
    }

    /// @brief 逐盘判定整盘相对闭材料的包覆、相触、跨界或分离，保留圆心归属。
    /// @pre 普通或代数材料与圆盘在同一平面。零直径为空材料，仍定位圆心。
    /// @post 按原序保留重复项。结果借用本次查询，可立即释放圆盘数组。
    /// @complexity N 为盘和单调片总数，K 为异组闭盒候选数。O((N+K) log(N+1))，
    /// 另计精确位长及圆心命中数。盒密集重叠时 K 可二次。
    /// @thread_safety 同步只读。精确容量、预算、取消或核验失败无部分结果。
    pub fn classify_disks(&self, disks:&[Disk]) -> Result<RegionDiskPlacements<'_>> {
        self.classify_disks_with_cancel(disks,CancellationToken::empty())
    }

    /// 可取消版，提交前再次观察取消。
    pub fn classify_disks_with_cancel(
        &self, disks:&[Disk], cancel:CancellationToken<'_>,
    ) -> Result<RegionDiskPlacements<'_>> {
        let outer = size_of::<(
            [&[Disk];4], [Result<RegionDiskPlacements<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.classify_disks(disks,cancel,outer as u64)
    }
}

use crate::RoundSegment;

impl RegionConnectivity<'_> {
    /// @brief 批量量测完整闭圆端直段到材料真边界的距离，含孔壁。
    /// @pre limit_nm 是显式整纳米上限，可为零。零长正段等同于圆盘。
    /// @post 按原序返回确值、相邻整数之间的开区间、超限或无点对。相遇时距离为零。
    /// 原始分类及首尾位置由 placements() 给出。释放输入数组后结果仍随查询可读。
    /// @complexity N 个请求与单调片，K 对扩大闭盒候选，O((N+K) log(N+1)+K log(limit_nm+2))。
    /// 另计端点命中与精确位长，稠密相遇可能二次。
    /// @thread_safety 同步只读，容量、预算、取消和核验失败不交付部分结果。
    pub fn round_segment_boundary_gaps(
        &self, segments:&[RoundSegment], limit_nm:u32,
    ) -> Result<RegionRoundSegmentGaps<'_>> {
        self.round_segment_boundary_gaps_with_cancel(segments,limit_nm,CancellationToken::empty())
    }

    /// 可取消版，清理暂存后再观察最终移交取消。
    pub fn round_segment_boundary_gaps_with_cancel(
        &self, segments:&[RoundSegment], limit_nm:u32, cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSegmentGaps<'_>> {
        let outer = size_of::<(
            [&[RoundSegment];4], [Result<RegionRoundSegmentGaps<'_>>;3], [CancellationToken<'_>;3], [u32;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.round_segment_boundary_gaps(segments,limit_nm,cancel,outer as u64)
    }

    /// @brief 逐项判定整条圆端直段或直槽相对材料的位置，保留首尾中心点归属。
    /// @pre 中心段为闭段。正直径零长段是闭盘，零直径为空材料。可用普通或代数区域。
    /// @post 按原序给出分类，反转中心段只交换首尾。结果借用查询，可先释放输入数组。
    /// @complexity N 为查询及单调片总数，K 为异组闭盒候选数。O((N+K) log(N+1))，
    /// 另计精确位长及端点命中。密集相遇可二次，长斜段的盒可能较宽。
    /// @thread_safety 同步只读。容量、预算、取消或核验失败不交付部分结果。
    pub fn classify_round_segments(&self, segments:&[RoundSegment]) -> Result<RegionRoundSegmentPlacements<'_>> {
        self.classify_round_segments_with_cancel(segments,CancellationToken::empty())
    }

    /// 可取消版。最终移交前再次检查取消。
    pub fn classify_round_segments_with_cancel(
        &self, segments:&[RoundSegment], cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSegmentPlacements<'_>> {
        let outer = size_of::<(
            [&[RoundSegment];4], [Result<RegionRoundSegmentPlacements<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.classify_round_segments(segments,cancel,outer as u64)
    }

    /// @brief 逐段列出进入圆端材料或只与其边界接触的全部真边，保留两侧分量。
    /// @post 同一原边只列一次，进入优先。零径、空目标和未命中均为空行。
    /// @complexity 在整段分类之外，H 次命中另需 O(H log(H+1)) 排序和线性暂存。
    /// @thread_safety 同步只读。结果借用当前查询，失败不交付部分结果。
    pub fn trace_round_segments(&self, segments:&[RoundSegment]) -> Result<RegionRoundSegmentTrace<'_>> {
        self.trace_round_segments_with_cancel(segments,CancellationToken::empty())
    }

    /// 可取消版。分类、两端位置与原边表一并交付。
    pub fn trace_round_segments_with_cancel(
        &self, segments:&[RoundSegment], cancel:CancellationToken<'_>,
    ) -> Result<RegionRoundSegmentTrace<'_>> {
        let outer = size_of::<(
            [&[RoundSegment];4], [Result<RegionRoundSegmentTrace<'_>>;3], [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.index.trace_round_segments(segments,cancel,outer as u64)
    }
}

use crate::WireSet;
use cosmos_region_boundary_checker::{PublishedWireComponentPartition, partition_wire_components};
pub use cosmos_region_boundary_checker::WireComponentSpan;

/// 本次连通查询中的线集分段。所有编号与 connectivity() 相同。
pub struct WireComponentPartition<'a> {
    connectivity: &'a RegionConnectivity<'a>,
    wire: &'a WireSet,
    index: PublishedWireComponentPartition<'a>,
}

impl<'a> WireComponentPartition<'a> {
    pub fn connectivity(&self) -> &'a RegionConnectivity<'a> { self.connectivity }
    pub fn wire(&self) -> &'a WireSet { self.wire }
    pub fn len(&self) -> usize { self.index.len() }
    pub fn is_empty(&self) -> bool { self.index.is_empty() }

    /// O(1) 借用第 i 个曲段及其开部和两端的归属，越界返回 None。
    pub fn get(&self, i: usize) -> Option<WireComponentSpan<'_>> { self.index.get(i) }

    /// 规范线边按自身方向遍历的连续行号，边号无效时返回 None。
    pub fn edge_range(&self, edge: usize) -> Option<core::ops::Range<usize>> {
        self.index.edge_range(edge)
    }
}

impl RegionConnectivity<'_> {
    /// @brief 对规范线集精确分段，分别定位开部与两个端点，保留原材料边号。
    /// @pre 线集与材料使用同一坐标系。两者都可以为空。
    /// @post 完整覆盖每条线边，允许辅助切口。孔从 1 开始，0 表示无界外部。
    /// @complexity 一次共同排列，另按真实边界命中出现 H 做 O(H log(H+1)) 排序。
    /// @thread_safety 同步只读并借用目录和线集。失败时不返回部分结果。
    pub fn partition_wire<'a>(&'a self, wire: &'a WireSet) -> Result<WireComponentPartition<'a>> {
        self.partition_wire_with_cancel(wire, CancellationToken::empty())
    }

    /// 可取消版。计算中以及交付几何与两张目录之前检查取消。
    pub fn partition_wire_with_cancel<'a>(
        &'a self, wire: &'a WireSet, cancel: CancellationToken<'_>,
    ) -> Result<WireComponentPartition<'a>> {
        let outer = size_of::<(
            [&WireSet; 4], [&Self; 4], [CancellationToken<'_>; 3],
            [Result<WireComponentPartition<'_>>; 4], [Result<PublishedWireComponentPartition<'_>>; 2], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        let index = partition_wire_components(&wire.0, &self.index, cancel, outer as u64)?;
        Ok(WireComponentPartition { wire, connectivity: self, index })
    }
}
