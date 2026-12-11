use super::{
    geometry::{carrier, coordinate},
    probe_record::{FaceProbeSlot, ProbeReadCapacity},
    storage::{ProbeEdgeSlot, ProbeHeightSlot, value_bits},
};
use crate::{ArrangementComponents, PrimitiveFragment, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::alloc::Layout;

pub(super) const EVIDENCE_RATIONALS: usize = 8;
pub(super) const WORK_RATIONALS: usize = 16;
pub(super) const WORK_NATURALS: usize = 16;

/// 同批探测的独占容量。幅值大小取实际已形成的精确分量位长和调用方的精化许可。
pub struct ArrangementFaceCapacity {
    pub(super) edges: usize,
    pub(super) heights: usize,
    pub(super) projection_order: usize,
    pub(super) projection_tree: usize,
    pub(super) cycles: usize,
    pub(super) nodes: usize,
    pub(super) probes: usize,
    pub(super) read: ProbeReadCapacity,
    pub(super) work_words: usize,
    pub(super) comparison: QuadraticComparisonCapacity,
    pub(super) workspace: BufferLayout<u32>,
    pub(super) amplitudes: BufferLayout<u32>,
}

impl ArrangementFaceCapacity {
    pub fn edge_slots(&self) -> usize {
        self.edges
    }
    pub fn height_slots(&self) -> usize {
        self.heights
    }
    pub fn projection_order_slots(&self) -> usize {
        self.projection_order
    }
    pub fn projection_tree_slots(&self) -> usize {
        self.projection_tree
    }
    pub fn probe_slots(&self) -> usize {
        self.probes
    }
    /// `cycle_faces` 和 `cycle_next` 各需此长度。
    pub fn cycle_slots(&self) -> usize {
        self.cycles
    }
    /// `group_roots` 和 `face_first` 各需此长度，含外部标记。
    pub fn group_slots(&self) -> usize {
        self.nodes
    }
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
    pub fn amplitudes_layout(&self) -> BufferLayout<u32> {
        self.amplitudes
    }
    /// 读取任一分量见证时需要的独占暂存；可复用构造工作区的等长前缀。
    pub fn probe_workspace_layout(&self) -> BufferLayout<u32> {
        self.read.layout
    }
}

impl ArrangementComponents<'_, '_, '_, '_> {
    /// @brief 为全有理直线段骨架计算严格隔离见证的二分位数上界。
    /// @pre 未归并分量互不相交，端点均为精确有理值。
    /// @post 对位长不超过 G 的实际有理载体和端点给出 6G+3。
    /// 不相交分量的边或在某一坐标投影上与点严格分离，间隔大于 2^(-2G)，
    /// 或点到载体的代入残差非零，共分母小于 2^(5G)。窗口每轴扰动小于
    /// 2·2^(-n)，乘两轴系数后的合计扰动小于 2^(G+2-n)，严格小于残差。
    /// @complexity O(V+A) 读取，V 为实际顶点数，A 为实际原子边数，无申请。
    pub fn segment_face_refinement_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        observe(cancel)?;
        if self.vertex_count() == 0 {
            return Ok(0);
        }
        affine(actual_bits(self, true, cancel)?, 6, 3)
    }

    /// @brief 给出有理直线及解析圆弧骨架的隔离精化停止位数。
    /// @pre 已完成共同排列和圆弧左右极值细分，待隔离分量与其他分量互不相交。
    /// @post G 取实际载体系数、顶点及极值锚点的全部有理分量位长。规范 01
    /// §4.18 引理 K 给出 W=120(11G+9)。两坐标减圆心的有理中心各至多
    /// 2G+1 位。平方中心之和加两根内数、再减半径平方至多 11G+8 位。
    /// 两根项系数、直线残差及轴向间隔的参数均受此位宽覆盖。非零残差严格大于
    /// 2^(-W-3)。有裕量窗口每轴扰动小于 2·2^(-n)，在两种载体方程上
    /// 分别造成小于 2^(G+3-n) 和 2^(G+6-n) 的误差。取 n=W+G+11
    /// 保持残差符号。载体上但不在闭子边的点由闭投影或圆心半平面的
    /// 严格间隔排除；该比较的位长同样受引理 K 的参数上界覆盖。
    /// @return 停止位数、容量溢出或取消。空骨架返回零。
    /// @complexity O(V+A) 读取，V 含锚点，A 为原子边数，无申请。
    pub fn line_arc_face_refinement_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        observe(cancel)?;
        if self.vertex_count() == 0 {
            return Ok(0);
        }
        let g = actual_bits(self, false, cancel)?;
        let parameter = affine(g, 11, 9)?;
        affine(parameter, 120, affine(g, 1, 11)?)
    }

    /// @brief 读取同一骨架全部细分点、圆极值及原子边载体的有理分量位长上界。
    /// @return 分子幅值和分母的最大数学位长，至少为一。计入有理中心与二次根内数。
    /// 支持直线段与解析圆弧。取消及骨架读取错误原传。
    /// @complexity V 个细分点及 A 条原子边用 O(V+A) 次描述读取及常量控制空间，无申请。
    /// @thread_safety 仅读取当前不可变骨架。
    pub fn subdivision_input_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        observe(cancel)?;
        actual_bits(self, false, cancel)
    }

    /// 逐点和逐边的扫描依次执行，按两段同时活跃的只读描述取较大者。
    pub fn subdivision_input_bits_control_bytes() -> usize {
        use crate::{EventEdgeView, FragmentIntersectionPoint, arrangement_faces::geometry::Scalar};
        use cosmos_numeric::{QuadraticBranch, RationalRef};
        use core::mem::size_of;
        type Rational<'a> = RationalRef<'a, 'a>;
        type Point<'a> = FragmentIntersectionPoint<'a, 'a, 'a, 'a, 'a>;
        let controls = size_of::<(&Self, [CancellationToken<'_>; 2], [usize; 4], u64, Result<u64>)>();
        let vertex = size_of::<(
            Option<Point<'_>>, Point<'_>, Result<Scalar<'_>>, Scalar<'_>,
            Option<Result<(QuadraticBranch, &Rational<'_>)>>, [&Rational<'_>; 2],
        )>();
        let atom = size_of::<(
            Option<EventEdgeView>, Option<PrimitiveFragment<'_, '_, '_>>,
            Result<PrimitiveFragment<'_, '_, '_>>, PrimitiveFragment<'_, '_, '_>,
            [&Rational<'_>; 3],
        )>();
        controls + vertex.max(atom)
    }

    /// @brief 规划本批面构造，不写存储。O(V+A)，V 为顶点数，A 为原子边数。
    /// `max_refinement_bits` 限制有理窗口的最大二分位数。即使窗口实际很粗，
    /// 一次调用也只消费该许可预备的槽；达到许可尚未隔离则按容量不足处理。
    pub fn arrangement_faces_capacity(
        &self,
        max_refinement_bits: u64,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementFaceCapacity> {
        observe(cancel)?;
        let edges = self.half_edge_count() / 2;
        let atoms = self.rotation().events().edge_count();
        let heights = self
            .vertex_count()
            .checked_add(scale(atoms, 2)?)
            .ok_or_else(overflow)?;
        let projection_order = scale(edges, 2)?;
        let projection_tree = if edges == 0 {
            0
        } else {
            scale(edges.checked_next_power_of_two().ok_or_else(overflow)?, 2)?
        };
        let cycles = self.cycle_count();
        let nodes = cycles.checked_add(1).ok_or_else(overflow)?;
        let probes = self.components().len();
        validate_layout::<ProbeEdgeSlot>(edges)?;
        validate_layout::<ProbeHeightSlot>(heights)?;
        validate_layout::<FaceProbeSlot>(probes)?;
        for count in [projection_order, projection_tree, cycles, nodes] {
            validate_layout::<usize>(count)?;
        }
        if probes == 0 {
            return Ok(ArrangementFaceCapacity {
                edges,
                heights,
                projection_order,
                projection_tree,
                cycles,
                nodes,
                probes,
                read: ProbeReadCapacity::new(1, false)?,
                work_words: 0,
                comparison: quadratic_comparison_capacity(1)?,
                workspace: layout(0)?,
                amplitudes: layout(0)?,
            });
        }

        let capacity = heights.checked_add(2).ok_or_else(overflow)?;
        let count_bits = u64::from(usize::BITS - capacity.leading_zeros());
        let g = actual_bits(self, false, cancel)?;
        // 根窗先算 r<<2n，再取商的整数根，最后在分母 2^(n+1) 上加减至多四个单位。
        // 矩形各边及西向起点的有理加减许可由 b 覆盖。
        let b = affine(g, 2, affine(max_refinement_bits, 2, 10)?)?;
        // s=b_low+j*(b_high-b_low)/(M+2)。两次整数运算各按 m 位许可。
        let s = affine(b, 3, affine(count_bits, 2, 5)?)?;
        // 水平线根和圆根内数 `rho-(s-k)^2` 中较宽者，含有理原语中间许可。
        let hit = affine(s, 2, affine(g, 4, 8)?)?;
        // 矩形残差用四次乘法、距离平方和及精确比较；工作槽另含归约所需一位。
        let arithmetic = affine(s, 4, affine(g, 6, 16)?)?;
        let comparison = quadratic_comparison_capacity(hit)?;
        let read = ProbeReadCapacity::new(hit, true)?;
        let work_words = NaturalCapacity::for_max_bits(arithmetic)?.limb_capacity();
        let working = scale(work_words, 2 * WORK_RATIONALS + WORK_NATURALS)?;
        let workspace = layout(
            working
                .checked_add(comparison.amplitude_layout().capacity())
                .ok_or_else(overflow)?
                .max(read.layout.capacity()),
        )?;
        let amplitudes = layout(scale(
            scale(probes, 2 * EVIDENCE_RATIONALS)?,
            read.value_words(),
        )?)?;
        Ok(ArrangementFaceCapacity {
            edges,
            heights,
            projection_order,
            projection_tree,
            cycles,
            nodes,
            probes,
            read,
            work_words,
            comparison,
            workspace,
            amplitudes,
        })
    }
}

fn actual_bits(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    rational_segments_only: bool,
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut bits = 1;
    for vertex in 0..skeleton.vertex_count() {
        observe(cancel)?;
        for axis in 0..2 {
            let p = coordinate(skeleton, vertex, axis)?;
            bits = bits.max(value_bits(&[p.center]));
            if let Some((_, b)) = p.root {
                if rational_segments_only {
                    return Err(Error::new(ErrorCode::ContractMismatch));
                }
                bits = bits.max(value_bits(&[b]));
            }
        }
    }
    for atom in 0..skeleton.rotation().events().edge_count() {
        observe(cancel)?;
        let terms = match carrier(skeleton, atom)? {
            PrimitiveFragment::Segment { line, .. } => [line.a, line.b, line.c],
            PrimitiveFragment::Arc { .. } if rational_segments_only => {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
            PrimitiveFragment::Arc { circle, .. } => [circle.h, circle.k, circle.radius_squared],
        };
        bits = bits.max(value_bits(&terms));
    }
    Ok(bits)
}

fn scale(n: usize, k: usize) -> Result<usize> {
    n.checked_mul(k).ok_or_else(overflow)
}

fn affine(n: u64, k: u64, plus: u64) -> Result<u64> {
    n.checked_mul(k)
        .and_then(|v| v.checked_add(plus))
        .ok_or_else(overflow)
}

pub(super) fn layout(n: usize) -> Result<BufferLayout<u32>> {
    BufferLayout::for_capacity(u64::try_from(n).map_err(|_| overflow())?)
}

fn validate_layout<T>(n: usize) -> Result<()> {
    Layout::array::<T>(n).map(|_| ()).map_err(|_| overflow())
}

pub(super) fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
