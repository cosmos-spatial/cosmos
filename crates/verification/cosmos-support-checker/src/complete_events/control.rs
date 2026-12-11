use crate::{SupportCoordinate, SupportPoint, SupportRational};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    BoundEventMergePlan, CandidatePoints, CompleteEventMerge, EventMergeStorage, ExactPoint,
    FaceProbeEvidence, FragmentCandidateCapacity, FragmentCandidateWorkspace, FragmentCandidates, FragmentIntersection,
    FragmentIntersectionComponent, FragmentIntersectionPoint, FragmentPairCapacity,
    LineCircleCapacity, LineCircleInput, OverlapComponents, PointInput, PrimitiveFragment,
    PreparedFragmentCandidates, QualifiedContours, QualifiedFragment, RationalCircleInput,
    RationalLineInput, RefinedPointView, SameCircleArcsInput, SupportPredicates,
};
use cosmos_numeric::{
    IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, QuadraticBranch,
    QuadraticComparisonCapacity, QuadraticRef, QuadraticWorkspace, RadicalRef,
    RationalOperationCapacity, RationalRef, RationalSlot, RationalWorkspace,
    integer_representation_control_cost, natural_addition_control_cost, natural_division_control_cost,
    natural_gcd_control_cost, natural_left_shift_control_cost, natural_multiplication_control_cost,
    natural_representation_control_cost, natural_square_root_control_cost, natural_subtraction_control_cost,
    rational_comparison_control_cost, rational_normalization_control_cost, rational_square_control_cost,
    rational_word_arithmetic_control_cost,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, mem::{MaybeUninit, size_of}};

/// 完整事件入口的存储控制。最多十个槽 owner，候选扫描整体归还另有四个移交槽。
/// 候选与事件的实际数组容量由同次账目另计。
pub(crate) fn contour_event_storage_control_bytes() -> usize {
    14 * size_of::<BudgetedScratch<'_, u64>>()
        + step::<FragmentCandidateCapacity, FragmentCandidates<'_, '_, '_, '_, '_>, FragmentCandidateWorkspace<'_>>()
        + size_of::<([PreparedFragmentCandidates<'_, '_, '_, '_, '_>; 2], Result<PreparedFragmentCandidates<'_, '_, '_, '_, '_>>)>()
        + step::<BoundEventMergePlan<'_, '_, '_, '_, '_>, CompleteEventMerge<'_, '_, '_, '_, '_>, EventMergeStorage<'_, '_, '_, '_, '_, '_>>()
        + BoundEventMergePlan::planning_control_bytes()
}

fn step<Capacity, View, Storage>() -> usize {
    2 * size_of::<Capacity>() + size_of::<Result<Capacity>>()
        + size_of::<View>() + size_of::<Result<View>>() + 2 * size_of::<Storage>()
}

/// 串行调用的底层算术族复用该份控制额度。见证和几何包装的活跃对象另计。
/// 每个来源都须可表示，包括未主导最大值者。
pub fn contour_event_numeric_leaf_bytes() -> Option<u64> {
    const SOURCES: [Option<u64>; 13] = [
        natural_representation_control_cost(), natural_addition_control_cost(),
        natural_subtraction_control_cost(), natural_left_shift_control_cost(),
        natural_multiplication_control_cost(), natural_division_control_cost(),
        natural_gcd_control_cost(), natural_square_root_control_cost(),
        integer_representation_control_cost(), rational_normalization_control_cost(),
        rational_comparison_control_cost(), rational_square_control_cost(),
        rational_word_arithmetic_control_cost(),
    ];
    const fn maximum(sources: &[Option<u64>]) -> Option<u64> {
        let mut peak = 0;
        let mut index = 0;
        while index < sources.len() {
            let Some(value) = sources[index] else { return None; };
            if value > peak { peak = value; }
            index += 1;
        }
        Some(peak)
    }
    const { maximum(&SOURCES) }
}

/// 完整事件共用的固定几何控制份额。包含闭盒、单对求交和独立嵌入检查的定长对象。
/// 外层另外计入预算账目、申请控制、批量槽与对应入口自己的消费控制。
pub fn contour_event_geometry_control_bytes(include_arcs: bool) -> usize {
    let candidates = size_of::<(
        [&mut [usize]; 4], [&[usize]; 4], [Primitive<'_>; 2], [Radical<'_>; 2],
        [Result<Ordering>; 3],
    )>() + traversal(8, 24);

    let pair = size_of::<(
        [Primitive<'_>; 4], [RationalLineInput<'_, '_, '_>; 2], [PointInput<'_, '_, '_>; 4],
        [RationalSlot<'_>; 7], [&mut RationalSlot<'_>; 2], [Rational<'_>; 5],
        [RationalWorkspace<'_>; 2], Result<Option<CandidatePoints<'_>>>,
        Result<FragmentIntersection<'_, '_, '_, '_>>, [Option<ExactPoint<'_>>; 2],
        Option<FragmentIntersectionComponent<'_, '_, '_, '_, '_>>,
        Result<FragmentPairCapacity>,
    )>() + traversal(8, 16);

    let checked = size_of::<(
        SupportPredicates<'_, '_>, [SupportPoint<'_>; 2], [Rational<'_>; 11],
        [SupportCoordinate<'_>; 4], [SupportRational<'_>; 3],
        [Option<Rational<'_>>; 4], [QuadraticRef<'_, '_, '_>; 7],
        [PointInput<'_, '_, '_>; 4], [Primitive<'_>; 3],
        [Point<'_>; 2], FaceProbeEvidence<'_>,
        [Result<FragmentPairCapacity>; 2], [&mut [u32]; 7], [&mut [u64]; 6],
        [Result<NaturalCapacity>; 4], [Radical<'_>; 4],
        [RefinedPointView<'_>; 2], [Result<RefinedPointView<'_>>; 2],
        [&mut [u64]; 2], &[u64],
        [QualifiedContours<'_, '_, '_, '_>; 3], [QualifiedFragment<'_, '_, '_>; 4],
        [Option<QualifiedFragment<'_, '_, '_>>; 2],
    )>() + traversal(12, 32);

    let curves = if include_arcs { arcs() } else { 0 };
    candidates + pair + checked + arithmetic() + fill_words_control_bytes() + curves
}

fn fill_words_control_bytes() -> usize {
    // 数值暂存依次申请和填充，一次只持有一个控制帧；各份活 owner 与数据容量另计。
    size_of::<(
        &ResourceLedger, usize, u32, CancellationToken<'_>, Result<BudgetedScratch<'_, u32>>,
        &mut BudgetedScratch<'_, u32>, &mut [MaybeUninit<u32>], &mut usize,
        [usize; 3], Result<()>
    )>()
}

fn arcs() -> usize {
    // 根轴和直圆构造顺序复用幅值区，保留根轴三个有理分量后进入直圆核。
    let pair = size_of::<(
        [RationalCircleInput<'_, '_, '_>; 4], [LineCircleInput<'_, '_, '_>; 2],
        [RationalSlot<'_>; 32], [&mut RationalSlot<'_>; 6],
        [Rational<'_>; 28], [RationalWorkspace<'_>; 3], [&mut [u32]; 16],
        [Option<Rational<'_>>; 4], [u32; 12], [ExactPoint<'_>; 2],
        Result<CandidatePoints<'_>>, Result<LineCircleCapacity>,
    )>() + size_of::<(
        SameCircleArcsInput<'_, '_, '_>, [PointInput<'_, '_, '_>; 8],
        [[usize; 4]; 3], [[bool; 4]; 2], [usize; 12],
        OverlapComponents<'_, '_, '_>, Result<OverlapComponents<'_, '_, '_>>,
    )>();

    let rotation_and_extrema = size_of::<(
        [RationalCircleInput<'_, '_, '_>; 4], [RationalSlot<'_>; 9],
        [Rational<'_>; 10], [RationalWorkspace<'_>; 2], [&mut [u32]; 3],
        [Option<(QuadraticBranch, Rational<'_>)>; 4], [Radical<'_>; 4],
        [Result<Ordering>; 4], [PointInput<'_, '_, '_>; 4], [u32; 2], [usize; 10],
    )>();

    // 双根式同号比较在首个单根符号判定后继续使用 p；其余描述和常数规范化另计。
    let two_radicals = size_of::<(
        [Rational<'_>; 7], RationalWorkspace<'_>, [Result<IntegerRef<'_>>; 2],
        [Result<NaturalCapacity>; 4], [Ordering; 3], IntegerSign, [&mut [u32]; 6],
    )>();

    pair + rotation_and_extrema + two_radicals
}

type Rational<'a> = RationalRef<'a, 'a>;
type Radical<'a> = RadicalRef<'a, 'a, 'a>;
type Primitive<'a> = PrimitiveFragment<'a, 'a, 'a>;
type Point<'a> = FragmentIntersectionPoint<'a, 'a, 'a, 'a, 'a>;

/// 逐路径的薄控制槽。切片按窗口、输入输出列、树和迭代借用计数。
/// 传入游标数涵盖目录索引、轴、方向、端点和比较状态，不乘输入规模。
fn traversal(slice_count: usize, cursor_count: usize) -> usize {
    slice_count * size_of::<&[u64]>() + cursor_count * size_of::<usize>()
        + size_of::<(
            [Result<usize>; 2], Result<Ordering>, Result<()>, [CancellationToken<'_>; 3],
        )>()
}

fn arithmetic() -> usize {
    // 完整符号核、短有理交叉积及闭盒包络顺序复用额度，均保留预检的工作区。
    // 四则的交叉积、符号和四个正规化规划独立计入；审定叶报价覆盖被调用自然数路径。
    let full = size_of::<(
        RationalOperationCapacity, [RationalWorkspace<'_>; 2], [&mut [u32]; 10],
        [Result<NaturalRef<'_>>; 5], [Result<IntegerRef<'_>>; 2], [Result<NaturalCapacity>; 7],
        Result<Rational<'_>>, [CancellationToken<'_>; 3], [u64; 2], [Ordering; 3],
    )>();
    let short = size_of::<(
        [Radical<'_>; 2], [Option<&Rational<'_>>; 2], [&Rational<'_>; 2],
        [IntegerRef<'_>; 2], [&[u32]; 4], [Option<u64>; 4], [u64; 4], [u128; 2],
        [Ordering; 6], [Option<Ordering>; 3], CancellationToken<'_>, Result<()>,
    )>();
    size_of::<(
        [Radical<'_>; 2], QuadraticWorkspace<'_>, [RationalSlot<'_>; 9], RationalWorkspace<'_>,
        Result<Rational<'_>>, Result<Ordering>, QuadraticComparisonCapacity,
    )>() + full.max(short).max(cosmos_numeric::bound_radical_interval_control_bytes())
}
