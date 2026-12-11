//! 由片段类型与 H/E 位数确定该组合的最坏分支幅值布局。
use crate::{
    LineCircleCapacity, PrimitiveFragment, line_circle_capacity,
    pair_construction::PairConstruction,
};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::num::NonZeroU64;

/// 单对查询的预备幅值布局。H 覆盖两载体的规范分子/分母，E 独立覆盖四端点的
/// 中心和根内数。控制对象、对齐和其它活输入按完整调用另计。
pub struct FragmentPairCapacity {
    pub(crate) h: u64,
    pub(crate) e: u64,
    pub(crate) construction: PairConstruction,
    pub(crate) qualification: QuadraticComparisonCapacity,
    pub(crate) filtering: QuadraticComparisonCapacity,
    workspace: BufferLayout<u32>,
    output: BufferLayout<u32>,
    predicate: BufferLayout<u32>,
}

pub(crate) struct LinePairCapacity {
    pub(crate) minor_words: usize,
    pub(crate) arithmetic_words: usize,
    pub(crate) coordinate_words: usize,
}

pub(crate) struct CirclePairCapacity {
    pub(crate) axis_words: usize,
    pub(crate) axis_storage_words: usize,
    pub(crate) arithmetic_words: usize,
    pub(crate) carrier: LineCircleCapacity,
}

/// 同一原始批的单对位许可。原始载体、端点资格及根轴构造仍依 H/E。
pub struct FragmentPairWidths {
    h: u64,
    e: u64,
    reduced_circle_axis: Option<NonZeroU64>,
}

impl FragmentPairWidths {
    /// H/E 分别覆盖载体及端点的规范有理分量。默认使用通用根轴界。
    pub fn new(h: u64, e: u64) -> Self {
        Self { h, e, reduced_circle_axis: None }
    }

    /// @brief 单独指定圆圆求交的下游线圆输入位宽。
    /// @pre 非空的 bound 覆盖同一批中所有异心圆对的规范根轴及任一原圆的三分量。
    /// @note 无可表示的收紧界时传 None。线圆内核仍在运算前核对实际六分量。
    pub fn with_reduced_circle_axis(mut self, bound: Option<NonZeroU64>) -> Self {
        self.reduced_circle_axis = bound;
        self
    }

    pub fn original_bits(&self) -> [u64; 2] {
        [self.h, self.e]
    }

    /// 规划同一批中实际片段对的工作和输出。复杂度和错误沿用通用单对规划。
    pub fn capacity(
        &self,
        first: PrimitiveFragment<'_, '_, '_>,
        second: PrimitiveFragment<'_, '_, '_>,
    ) -> Result<FragmentPairCapacity> {
        capacity_for_widths(
            matches!(first, PrimitiveFragment::Arc { .. }),
            matches!(second, PrimitiveFragment::Arc { .. }),
            self,
        )
    }

    /// 取全部配对类别的最大工作字数、输出字数和过滤位数。O(1)，无动态分配。
    pub fn recheck_layouts(&self) -> Result<(usize, usize, u64)> {
        recheck_layouts(self, &[(false, false), (false, true), (true, true)])
    }

    /// @brief 取线线复核的工作字数、输出字数和过滤位数。
    /// @pre 本布局内的每对原片都是线段，H/E 覆盖同一批的载体与原端点。
    /// @note 包含平行、同线重叠及端点接触的单对需求，容量错误沿用完整单对规划。
    /// @complexity O(1) 时间和控制空间，无动态分配。
    pub fn line_pair_layouts(&self) -> Result<(usize, usize, u64)> {
        recheck_layouts(self, &[(false, false)])
    }
}

impl FragmentPairCapacity {
    /// 完整交集查询用的已初始化独占工作区。调用结束后可立即复用。
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }

    /// 完整交集的独立已初始化输出区，活结果借用期间须保留。
    pub fn output_layout(&self) -> BufferLayout<u32> {
        self.output
    }

    /// 存在性查询的一块已初始化独占区，内部含临时候选输出。
    pub fn predicate_workspace_layout(&self) -> BufferLayout<u32> {
        self.predicate
    }
}

/// 按两输入的片段类型规划完整容量，接受操作数互换，无需判断载体位置关系。
/// H/E 均须大于零。只读枚举，不扫描实际位长。O(1) 时间与控制空间，无动态分配。
/// 位数、字数、usize/字节或两区合计溢出均返回 RepresentationCapacityExceeded。
pub fn fragment_pair_capacity(
    first: PrimitiveFragment<'_, '_, '_>,
    second: PrimitiveFragment<'_, '_, '_>,
    carrier_max_bits: u64,
    endpoint_max_bits: u64,
) -> Result<FragmentPairCapacity> {
    FragmentPairWidths::new(carrier_max_bits, endpoint_max_bits).capacity(first, second)
}

/// 按原片段载体及端点位许可返回全部配对类别的单对工作字数、输出字数和比较位数上界。
/// O(1)，与候选对清单或片段数量无关，无分配。三项溢出按单对容量错误返回。
pub fn fragment_pair_recheck_layouts(h: u64, e: u64) -> Result<(usize, usize, u64)> {
    FragmentPairWidths::new(h, e).recheck_layouts()
}

/// @brief 为轴向线段探针规划单对工作区字数、输出字数及用于读取交点的比较位宽。
/// @pre H/E 分别覆盖两侧的载体与端点。探针恒为线段；有任何可查询弧边时，`has_arc` 为真。
/// @post 覆盖线线配对，并在有弧边时覆盖操作数可交换的线圆配对。容量溢出沿用完整单对错误。
/// @complexity O(1) 时间和控制空间，无分配。
pub fn axis_probe_pair_layouts(h: u64, e: u64, has_arc: bool) -> Result<(usize, usize, u64)> {
    let kinds = [(false, false), (false, true)];
    recheck_layouts(&FragmentPairWidths::new(h, e), &kinds[..1 + usize::from(has_arc)])
}

fn recheck_layouts(widths: &FragmentPairWidths, kinds: &[(bool, bool)]) -> Result<(usize, usize, u64)> {
    let mut limits = (0, 0, 0);
    for &(first, second) in kinds {
        let cap = capacity_for_widths(first, second, widths)?;
        limits.0 = limits.0.max(cap.workspace_layout().capacity());
        limits.1 = limits.1.max(cap.output_layout().capacity());
        limits.2 = limits.2.max(cap.filtering.input_max_bits());
    }
    Ok(limits)
}

pub(crate) fn capacity_for_types(
    first_arc: bool,
    second_arc: bool,
    carrier_max_bits: u64,
    endpoint_max_bits: u64,
) -> Result<FragmentPairCapacity> {
    capacity_for_widths(first_arc, second_arc, &FragmentPairWidths::new(carrier_max_bits, endpoint_max_bits))
}

pub(crate) fn capacity_for_widths(
    first_arc: bool,
    second_arc: bool,
    widths: &FragmentPairWidths,
) -> Result<FragmentPairCapacity> {
    let [h, e] = widths.original_bits();
    if h == 0 || e == 0 {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let (construction, bits, work, out) = match (first_arc, second_arc) {
        (false, false) => plan_lines(h)?,
        (true, true) => plan_circles(h, widths.reduced_circle_axis)?,
        _ => {
            let carrier = line_circle_capacity(h)?;
            let (bits, work, out) = carrier_sizes(&carrier);
            (PairConstruction::Mixed(carrier), bits, work, out)
        }
    };
    let qualification = quadratic_comparison_capacity(h.max(e))?;
    let filtering = quadratic_comparison_capacity(h.max(e).max(bits))?;
    let work = work
        .max(qualification.amplitude_layout().capacity())
        .max(filtering.amplitude_layout().capacity());
    let predicate = work.checked_add(out).ok_or_else(overflow)?;
    Ok(FragmentPairCapacity {
        h,
        e,
        construction,
        qualification,
        filtering,
        workspace: layout(work)?,
        output: layout(out)?,
        predicate: layout(predicate)?,
    })
}

fn plan_lines(h: u64) -> Result<(PairConstruction, u64, usize, usize)> {
    // 通用有理操作许可 f+g+1。两积作差得到 4H+3 位许可，
    // 两个子式相除得到 8H+7 位许可；算术槽在最大步的结果许可上再加一位。
    let minor_bits = bits(h, 4, 3)?;
    let coordinate_bits = bits(minor_bits, 2, 1)?;
    let minor_words = words(minor_bits)?;
    let coordinate_words = words(coordinate_bits)?;
    let arithmetic_words = words(bits(coordinate_bits, 1, 1)?)?;
    let work = combined_words(minor_words, 10, arithmetic_words, 8)?;
    let out = combined_words(coordinate_words, 4, 0, 0)?;
    Ok((
        PairConstruction::Lines(LinePairCapacity {
            minor_words,
            arithmetic_words,
            coordinate_words,
        }),
        coordinate_bits,
        work,
        out,
    ))
}

pub(crate) fn plan_circles(h: u64, reduced: Option<NonZeroU64>) -> Result<(PairConstruction, u64, usize, usize)> {
    // 依原语许可，平方 2H+1，平方和 4H+3，q 为 5H+4，两 q 作差 10H+9。
    // 根轴的三个有理数在计算首圆候选期间仍活跃。其余暂存只在形成 q/轴时占用，
    // 可以与首圆候选构造工作区复用；完成构造后还可以与区间比较共用。
    let axis_bits = circle_axis_bits(h)?;
    let axis_words = words(axis_bits)?;
    let arithmetic_words = words(bits(axis_bits, 1, 1)?)?;
    let axis_storage_words = combined_words(axis_words, 6, 0, 0)?;
    let build = combined_words(axis_words, 10, arithmetic_words, 8)?;
    // 旧位界继续覆盖根轴和构造四则。约分后的六个输入只用于下游线圆定容。
    let line_circle_bits = reduced.map_or(axis_bits, |bound| axis_bits.min(bound.get()));
    let carrier = line_circle_capacity(line_circle_bits)?;
    let (candidate_bits, carrier_work, out) = carrier_sizes(&carrier);
    let work = axis_storage_words
        .checked_add(build.max(carrier_work))
        .ok_or_else(overflow)?;
    Ok((
        PairConstruction::Circles(CirclePairCapacity {
            axis_words,
            axis_storage_words,
            arithmetic_words,
            carrier,
        }),
        candidate_bits,
        work,
        out,
    ))
}

/// 归约前的圆圆根轴构造许可。圆圆下游的保守标量许可也沿用此界。
pub(crate) fn circle_axis_bits(h: u64) -> Result<u64> {
    bits(h, 10, 9)
}

fn carrier_sizes(capacity: &LineCircleCapacity) -> (u64, usize, usize) {
    (
        capacity.component_capacity().max_bits(),
        capacity.workspace_layout().capacity(),
        capacity.output_layout().capacity(),
    )
}

fn bits(value: u64, scale: u64, add: u64) -> Result<u64> {
    value
        .checked_mul(scale)
        .and_then(|v| v.checked_add(add))
        .ok_or_else(overflow)
}

fn words(bits: u64) -> Result<usize> {
    Ok(NaturalCapacity::for_max_bits(bits)?.limb_capacity())
}

fn combined_words(a: usize, a_count: usize, b: usize, b_count: usize) -> Result<usize> {
    a.checked_mul(a_count)
        .and_then(|first| {
            b.checked_mul(b_count)
                .and_then(|second| first.checked_add(second))
        })
        .ok_or_else(overflow)
}

fn layout(words: usize) -> Result<BufferLayout<u32>> {
    BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)
}

fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_probe_pair_layouts_cover_only_the_reachable_pairs() {
        for (h, e) in [(1, 1), (32, 513), (641, 64), (4096, 4096)] {
            let actual = |left, right| {
                let plan = capacity_for_types(left, right, h, e).unwrap();
                [
                    plan.workspace_layout().capacity() as u64,
                    plan.output_layout().capacity() as u64,
                    plan.filtering.input_max_bits(),
                ]
            };
            let measure = |arc| {
                let (work, output, bits) = axis_probe_pair_layouts(h, e, arc).unwrap();
                [work as u64, output as u64, bits]
            };
            let line = actual(false, false);
            let mixed = actual(true, false);
            assert_eq!(mixed, actual(false, true));
            assert_eq!(measure(false), line);
            assert_eq!(measure(true), core::array::from_fn(|i| line[i].max(mixed[i])));
            assert!(measure(true)[1] < actual(true, true)[1]);
        }
        assert_eq!(
            axis_probe_pair_layouts(u64::MAX, 1, true).unwrap_err().code,
            ErrorCode::RepresentationCapacityExceeded,
        );
    }
}
