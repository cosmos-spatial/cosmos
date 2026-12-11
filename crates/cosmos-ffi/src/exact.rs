//! 将平坦有理描述转接为既有精确轮廓，幅值始终借用 C 的字表。
use crate::{
    abi::{
        ARC_CCW, ARC_CW, CONTOUR_CLOSED, CONTOUR_OPEN, ExactContour, ExactFragment,
        MAX_RATIONAL_WORDS, Rational, SEGMENT,
    },
    context::{Context, bounded},
    object::Object,
    status::{ALLOCATION, ARGUMENT, COORDINATE, INTERNAL, LIMIT, Result, kernel},
};
use cosmos_api::{
    ArcDirection, IntegerSign,
    bridge::{
        self, ContourClosure, ContourInput, FragmentInputLimbs, PrimitiveFragment,
        QuadraticInputLimbs, QuadraticRef, RationalInputLimbs, RationalRef, ReborrowedFragment,
        ReborrowedFragmentView,
    },
};
use std::mem::{size_of, size_of_val};

// 有理重借使用四个 K+1 位槽。每幅值至多 640 位，进位各预留一个字。
const REBORROW_WORDS: usize = 4 * (MAX_RATIONAL_WORDS + 1);
const COORDINATE_LIMIT_NM: u64 = 1_000_000_000;
const COORDINATE_PRODUCT_WORDS: usize = MAX_RATIONAL_WORDS + 1;
const CONTROL: u64 = size_of::<(
    [Vec<u32>; 4],
    [u32; REBORROW_WORDS],
    [FragmentInputLimbs<'_>; 4],
    [ReborrowedFragment<'_>; 4],
    [ReborrowedFragmentView<'_, '_>; 4],
    [PrimitiveFragment<'_, '_, '_>; 4],
    [ContourInput<'_, '_, '_>; 4],
    [RationalInputLimbs<'_>; 8],
    [&[u32]; 6],
    [&RationalRef<'_, '_>; 6],
    [usize; 8],
    [u64; 6],
)>() as u64;

pub(crate) enum Mode { LegacyWire, LegacyRegion, CurveWire, CurveRegion }

impl Mode {
    fn material(&self) -> bool { matches!(self, Self::LegacyRegion | Self::CurveRegion) }
    fn bounded_center(&self) -> bool { matches!(self, Self::LegacyWire | Self::LegacyRegion) }
}

/// @brief 从按序互斥的有理幅值、片段及轮廓输入发布精确区域或一维支撑。
/// @pre C 输入已经检查数量与地址，直至返回始终只读，同批使用同一纳米坐标系。
/// @post 端点在每轴 ±1 m 闭区间。原版入口同样限制弧心，新曲线入口按有理载体核验。
/// 区域保留材料在左的严格边界，支撑保留开闭遍历关系。成功对象与 C 借用无关。
/// @complexity F 为片段数，C 为轮廓数，K 为最大幅值位数。
/// 适配耗时 O(F K³+C)，借用表 O(F+C)，重借暂存 O(K) 位，几何成本另计。
/// @thread_safety 账目和重借暂存为本次独占。已检视图仅借描述符及原字表。
pub(crate) fn build(
    context: &Context,
    fragments: &[ExactFragment],
    contours: &[ExactContour],
    words: &[u32],
    mode: Mode,
    control: u64,
) -> Result<Object> {
    let mut live = context.outer(
        0,
        control + CONTROL + (size_of_val(fragments) + size_of_val(contours) + size_of_val(words)) as u64,
    )?;
    validate_layout(context, fragments, contours, words.len(), mode.material())?;

    let mut checked = reserve(fragments.len(), &mut live)?;
    let mut workspace = [0; REBORROW_WORDS];
    let mut remaining = words;
    for fragment in fragments {
        context.check_cancel()?;
        let input = decode(fragment, &mut remaining)?;
        checked.push(input.reborrow(&mut workspace, context.cancel()).map_err(kernel)?);
    }
    let mut views = reserve(checked.len(), &mut live)?;
    for item in &checked {
        views.push(item.view(&mut workspace, context.cancel()).map_err(kernel)?);
    }
    let mut primitives = reserve(views.len(), &mut live)?;
    for view in &views {
        context.check_cancel()?;
        let fragment = view.fragment();
        check_coordinates(fragment, mode.bounded_center(), &mut workspace[..COORDINATE_PRODUCT_WORDS])?;
        primitives.push(fragment);
    }
    let mut ranges = reserve(contours.len(), &mut live)?;
    for contour in contours {
        context.check_cancel()?;
        let first = contour.first as usize;
        ranges.push(ContourInput {
            fragments: &primitives[first..first + contour.count as usize],
            closure: if contour.closure == CONTOUR_CLOSED {
                ContourClosure::Closed
            } else {
                ContourClosure::Open
            },
        });
    }

    // 原始批扫描完整字表、两张有效目录、载体和端点中心共七个 RationalRef，
    // 以及四个端点 QuadraticRef。其余描述对象和所有容量余量留在上层费用中。
    let covered = size_of_val(words)
        + size_of_val(ranges.as_slice())
        + size_of_val(primitives.as_slice())
        + fragments.len() * (7 * size_of::<RationalRef<'_, '_>>() + 4 * size_of::<QuadraticRef<'_, '_, '_>>());
    let outer = live.checked_sub(covered as u64).ok_or(INTERNAL)?;
    if mode.material() {
        bridge::region_exact(&ranges, outer, context.cancel()).map(Object::Region)
    } else {
        bridge::wire_exact(&ranges, outer, context.cancel()).map(Object::Wire)
    }
    .map_err(kernel)
}

/// @brief 核对已检有理端点的每轴物理范围。原版入口同时核对弧心。
/// @pre 幅值各至多 20 字，分母严格为正，工作区至少有 21 字且与输入分离。
/// @return 等于边界时成功。任一坐标越界时返回 `COORDINATE`。
/// @complexity K 为幅值最大字数，时间与可重用暂存均为 O(K)。
/// @note 线载体系数与平方半径仍由原精确发布核验。
fn check_coordinates(
    fragment: PrimitiveFragment<'_, '_, '_>, bounded_center: bool, product: &mut [u32],
) -> Result<()> {
    let endpoints = match fragment {
        PrimitiveFragment::Segment { endpoints, .. } => endpoints,
        PrimitiveFragment::Arc { circle, endpoints, .. } => {
            if bounded_center {
                check_axis(circle.h, product)?;
                check_axis(circle.k, product)?;
            }
            endpoints
        }
    };
    for point in endpoints {
        check_axis(point.x.center(), product)?;
        check_axis(point.y.center(), product)?;
    }
    Ok(())
}

fn check_axis(value: &RationalRef<'_, '_>, product: &mut [u32]) -> Result<()> {
    let numerator = value.numerator().magnitude().limbs();
    let denominator = value.denominator().limbs();
    // |n/d| ≤ L 等价于 |n| ≤ L·d。逐字乘加的进位小于 L，完整中间值装入 u64。
    // 分母已规范，乘积保留末尾进位后可先比字数，再从最高字比较。
    let mut carry = 0;
    for (&word, slot) in denominator.iter().zip(product.iter_mut()) {
        let value = u64::from(word) * COORDINATE_LIMIT_NM + carry;
        *slot = value as u32;
        carry = value >> u32::BITS;
    }
    let mut width = denominator.len();
    if carry != 0 {
        product[width] = carry as u32;
        width += 1;
    }
    let order = numerator.len().cmp(&width)
        .then_with(|| numerator.iter().rev().cmp(product[..width].iter().rev()));
    if order.is_gt() {
        return Err(COORDINATE);
    }
    Ok(())
}

fn reserve<T>(count: usize, live: &mut u64) -> Result<Vec<T>> {
    bounded(*live, (count * size_of::<T>()) as u64)?;
    let mut values = Vec::new();
    values.try_reserve_exact(count).map_err(|_| ALLOCATION)?;
    *live = bounded(*live, (values.capacity() * size_of::<T>()) as u64)?;
    Ok(values)
}

fn validate_layout(
    context: &Context,
    fragments: &[ExactFragment],
    contours: &[ExactContour],
    word_count: usize,
    closed_material: bool,
) -> Result<()> {
    let mut end = 0;
    for contour in contours {
        context.check_cancel()?;
        if contour.first as usize != end
            || contour.count == 0
            || !(contour.closure == CONTOUR_CLOSED
                || (!closed_material && contour.closure == CONTOUR_OPEN))
        {
            return Err(ARGUMENT);
        }
        end += contour.count as usize;
        if end > fragments.len() {
            return Err(ARGUMENT);
        }
    }
    if end != fragments.len() {
        return Err(ARGUMENT);
    }
    let mut required = 0;
    for fragment in fragments {
        context.check_cancel()?;
        if !matches!(fragment.kind, SEGMENT | ARC_CCW | ARC_CW) {
            return Err(ARGUMENT);
        }
        for value in fragment.carrier.iter().chain(&fragment.start).chain(&fragment.end) {
            let numerator = value.numerator_words as usize;
            let denominator = value.denominator_words as usize;
            if numerator > MAX_RATIONAL_WORDS || denominator > MAX_RATIONAL_WORDS {
                return Err(LIMIT);
            }
            if !matches!(value.sign, -1..=1) || denominator == 0 {
                return Err(ARGUMENT);
            }
            required += numerator + denominator;
        }
    }
    if required != word_count {
        return Err(ARGUMENT);
    }
    Ok(())
}

fn decode<'a>(fragment: &ExactFragment, remaining: &mut &'a [u32]) -> Result<FragmentInputLimbs<'a>> {
    let mut read = |value: Rational| -> Result<RationalInputLimbs<'a>> {
        let sign = match value.sign {
            -1 => IntegerSign::Negative,
            0 => IntegerSign::Zero,
            1 => IntegerSign::Positive,
            _ => return Err(INTERNAL),
        };
        let (numerator, tail) = remaining
            .split_at_checked(value.numerator_words as usize)
            .ok_or(INTERNAL)?;
        let (denominator, tail) = tail
            .split_at_checked(value.denominator_words as usize)
            .ok_or(INTERNAL)?;
        *remaining = tail;
        Ok(RationalInputLimbs { sign, numerator, denominator })
    };
    let [a, b, c] = fragment.carrier;
    let coefficients = [read(a)?, read(b)?, read(c)?];
    let mut point = |[x, y]: [Rational; 2]| -> Result<[QuadraticInputLimbs<'a>; 2]> {
        Ok([
            QuadraticInputLimbs { center: read(x)?, radical: None },
            QuadraticInputLimbs { center: read(y)?, radical: None },
        ])
    };
    let endpoints = [point(fragment.start)?, point(fragment.end)?];
    let arc_direction = match fragment.kind {
        SEGMENT => None,
        ARC_CCW => Some(ArcDirection::Counterclockwise),
        ARC_CW => Some(ArcDirection::Clockwise),
        _ => return Err(INTERNAL),
    };
    Ok(FragmentInputLimbs { coefficients, endpoints, arc_direction })
}
