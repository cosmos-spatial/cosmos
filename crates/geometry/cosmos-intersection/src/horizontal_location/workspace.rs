use crate::{
    FragmentInputLimbs, RationalInputLimbs, ReborrowedFragment, ReborrowedFragmentView, SupportPredicates,
    check_rational_input, overlap_preflight::invalid, rational_steps::put, storage::{chunks, slots, work},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    IntegerSign, NaturalCapacity, QuadraticBranch, QuadraticComparisonCapacity, QuadraticRef, RadicalRef,
    RationalRef, RationalSlot, RationalWorkspace, add_rational, div_rational, mul_rational,
    quadratic_comparison_capacity, sub_rational,
};
use core::cmp::Ordering;

type SectionInput<'a, 'n> = (&'a [RationalRef<'n, 'n>; 3], Option<QuadraticBranch>);

/// 同一调用截线比较的独占幅值许可。输入分量及查询高度分量的位宽为 G。
pub struct HorizontalWorkspaceCapacity {
    words: usize,
    total: usize,
    compare: QuadraticComparisonCapacity,
}

impl HorizontalWorkspaceCapacity {
    /// 线根 `−(by+c)/a` 的分量至多 4G+1 位，圆根内数 `ρ−(y−k)²` 至多 5G+3 位。
    /// 每个有理原语的工作槽再覆盖约分及进位，取 5G+8 位。所有槽位等宽，仅本调用复用。
    pub fn new(input_bits: u64) -> Result<Self> {
        let g = input_bits.max(32);
        let bits = g.checked_mul(5).and_then(|v| v.checked_add(8)).ok_or_else(overflow)?;
        let words = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
        let compare = quadratic_comparison_capacity(bits)?;
        let total = words.checked_mul(16).and_then(|v| v.checked_add(compare.amplitude_layout().capacity()))
            .ok_or_else(overflow)?;
        Ok(Self {words, total, compare})
    }

    pub fn words(&self) -> usize { self.total }
}

/// @brief 水平定位精确算术及借用式坐标的共用暂存。
/// @pre 所有片段幅值和查询高度均受原容量覆盖，调用方独占完整初始化的工作区。
/// @complexity 每次比较做常数次有理与二次运算，O(G³) 时间及 O(G) 位独占暂存。
/// @thread_safety 各调用私有暂存。原幅值只读，比较结果不借暂存。
pub struct HorizontalWorkspace<'w, 'c> {
    pub predicates: SupportPredicates<'w, 'c>,
    values: &'w mut [u32],
    operations: RationalWorkspace<'w>,
    words: usize,
    cancel: CancellationToken<'c>,
}

impl<'w, 'c> HorizontalWorkspace<'w, 'c> {
    pub fn new(buffer: &'w mut [u32], capacity: &'c HorizontalWorkspaceCapacity, cancel: CancellationToken<'c>) -> Result<Self> {
        let buffer = buffer.get_mut(..capacity.total).ok_or_else(invalid)?;
        let (values, tail) = buffer.split_at_mut(capacity.words * 8);
        let (arithmetic, compare) = tail.split_at_mut(capacity.words * 8);
        Ok(Self { predicates: SupportPredicates::new(compare, &capacity.compare, cancel)?, values,
            operations: work(chunks(arithmetic, capacity.words)), words: capacity.words, cancel })
    }

    pub fn reborrow<'a>(&mut self, input: &FragmentInputLimbs<'a>) -> Result<ReborrowedFragment<'a>> {
        input.reborrow(self.values, self.cancel)
    }

    pub fn view<'a, 'n>(&mut self, source: &'a ReborrowedFragment<'n>) -> Result<ReborrowedFragmentView<'a, 'n>> {
        source.view(self.values, self.cancel)
    }

    /// 比较实际分支的端点坐标与整纳米查询值。等号由原二次幅值决定。
    pub fn coordinate_cmp(&mut self, coordinate: RadicalRef<'_, '_, '_>, integer: i32) -> Result<Ordering> {
        let value = scalar_words(i64::from(integer), 1)?;
        let value = rational(&value, self.cancel)?;
        self.predicates.bound_scalars(coordinate, (&QuadraticRef::rational(&value)).into())
    }

    /// 比较两支在同一个精确高度的交点 x。`twice_y` 为该高度精确乘二后的整数。
    /// 两支必须均包含该闭高度。圆的极点根内数为零，直接比较有理中心。
    pub fn sections_cmp(&mut self, a: SectionInput<'_, '_>, b: SectionInput<'_, '_>, twice_y: i64) -> Result<Ordering>
    {
        let height = scalar_words(twice_y, 2)?;
        let y = rational(&height, self.cancel)?;
        let [a_out, b_out, tmp, next] = slots(self.values, self.words);
        let x_a = section(a, &y, a_out, [&mut *tmp.numerator, &mut *tmp.denominator],
            [&mut *next.numerator, &mut *next.denominator], &mut self.operations, self.cancel)?;
        let x_b = section(b, &y, b_out, [tmp.numerator, tmp.denominator],
            [next.numerator, next.denominator], &mut self.operations, self.cancel)?;
        self.predicates.bound_scalars(x_a.radical()?, x_b.radical()?)
    }

    /// 比较闭分支在整纳米高度的真实交点 x 与查询 x。调用方须先确认高度在闭分支内。
    pub fn section_cmp_point(&mut self, branch: SectionInput<'_, '_>, [x, y]: [i32; 2]) -> Result<Ordering>
    {
        let [x, y] = [scalar_words(i64::from(x), 1)?, scalar_words(i64::from(y), 1)?];
        let [x, y] = [rational(&x, self.cancel)?, rational(&y, self.cancel)?];
        let [out, tmp, next, _] = slots(self.values, self.words);
        let found = section(branch, &y, out, [tmp.numerator, tmp.denominator],
            [next.numerator, next.denominator], &mut self.operations, self.cancel)?;
        self.predicates.bound_scalars(found.radical()?, (&QuadraticRef::rational(&x)).into())
    }
}

fn scalar_words(n: i64, d: u32) -> Result<(IntegerSign, [u32; 1], [u32; 1])> {
    let [n, d] = if d == 2 && n % 2 == 0 {[n / 2, 1]} else {[n, i64::from(d)]};
    let sign = if n < 0 { IntegerSign::Negative } else if n > 0 { IntegerSign::Positive } else { IntegerSign::Zero };
    Ok((sign, [u32::try_from(n.unsigned_abs()).map_err(|_| overflow())?], [d as u32]))
}

fn rational<'a>((sign, numerator, denominator): &'a (IntegerSign, [u32; 1], [u32; 1]), cancel: CancellationToken<'_>)
    -> Result<RationalRef<'a, 'a>>
{
    let numerator = if matches!(sign, IntegerSign::Zero) { &[] } else { numerator.as_slice() };
    let limbs = RationalInputLimbs { sign: *sign, numerator, denominator };
    let slot = NaturalCapacity::for_max_bits(32)?;
    check_rational_input(limbs, &mut [0; 8], &slot, &NaturalCapacity::for_max_bits(33)?, cancel)
}

enum Section<'a, 'n, 'o> {
    Line(RationalRef<'o, 'o>),
    Pole(&'a RationalRef<'n, 'n>),
    Circle(&'a RationalRef<'n, 'n>, QuadraticBranch, RationalRef<'o, 'o>),
}

impl Section<'_, '_, '_> {
    fn radical(&self) -> Result<RadicalRef<'_, '_, '_>> {
        match self {
            Self::Line(x) => Ok((&QuadraticRef::rational(x)).into()),
            Self::Pole(x) => Ok((&QuadraticRef::rational(x)).into()),
            Self::Circle(center, branch, delta) => RadicalRef::new(center, *branch, delta),
        }
    }
}

fn section<'a, 'n, 'o>(
    ([a, b, c], side): SectionInput<'a, 'n>, y: &RationalRef<'_, '_>, output: RationalSlot<'o>,
    [tn, td]: [&mut [u32]; 2], [nn, nd]: [&mut [u32]; 2], operations: &mut RationalWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<Section<'a, 'n, 'o>> {
    let [temp, next] = [RationalSlot { numerator: tn, denominator: td }, RationalSlot { numerator: nn, denominator: nd }];
    let Some(side) = side else {
        let by = put(mul_rational, b, y, temp, operations, cancel)?;
        let top = put(add_rational, &by, c, next, operations, cancel)?.into_negated();
        return Ok(Section::Line(put(div_rational, &top, a, output, operations, cancel)?));
    };
    let d = put(sub_rational, y, b, temp, operations, cancel)?;
    let square = put(mul_rational, &d, &d, next, operations, cancel)?;
    let delta = put(sub_rational, c, &square, output, operations, cancel)?;
    match delta.numerator().sign() {
        IntegerSign::Negative => Err(invalid()),
        IntegerSign::Zero => Ok(Section::Pole(a)),
        IntegerSign::Positive => Ok(Section::Circle(a, side, delta)),
    }
}

fn overflow() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
