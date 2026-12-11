//! 以幂相位和精确圈数判定一个候选是否为指定比例点。

use super::{
    arc,
    complex_table::{AlgebraWork, ComplexTable, array_mut, point_basis, slots},
    location, phase_order,
    winding::{TurnCount, power},
};
use crate::{
    FragmentPointLocation, PointInput, QualifiedFragment, overlap_preflight::observe,
    point_components::decompose,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticComparisonCapacity, RadicalTable,
    RationalRef, compare_natural, field_integer,
};
use core::cmp::Ordering;

/// 核对候选是否为源有向弧按约分比例 t 分出的唯一点。False 只否定当前候选。
/// t 必须在 [0,1]。正分母及既约性由 RationalRef 保证，边界比例直接核对应端点。
/// 源是已检非整圆弧。候选先核共享域、原圆与开弧资格，再检完整相位提升。
/// 144 有理槽依次为换基 4、偏移 1、七组复 table 112、叉积 8、乘加 6、符号 13。
/// 每表只访问实用的 2^k 个掩码。圈数两区独占，最大各需对应指数的规范自然数字数。
/// 对 n 位分母，O(n) 次相位组合，实际系数位长最坏 O(b(L+1))，L 为输入高度。
/// 无动态申请或共享状态。非法输入、短区、取消或失败不返回数学否定。
pub fn verify_arc_ratio_point(
    source: QualifiedFragment<'_, '_, '_>,
    candidate: PointInput<'_, '_, '_>,
    t: &RationalRef<'_, '_>,
    storage: &mut FieldStorage<'_, 144>,
    counts: [&mut [u32]; 2],
    comparison: (&mut [u32], &QuadraticComparisonCapacity),
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let source_input = arc(source)?;
    let a = t.numerator().magnitude();
    let b = t.denominator();
    let bound = compare_natural(a, b, cancel)?;
    if matches!(t.numerator().sign(), IntegerSign::Negative) || bound == Ordering::Greater {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let location = location(source, &source_input, candidate, comparison, cancel)?;
    if a.limbs().is_empty() {
        return Ok(location == FragmentPointLocation::Start);
    }
    if bound == Ordering::Equal {
        return Ok(location == FragmentPointLocation::End);
    }
    if location != FragmentPointLocation::Interior {
        return Ok(false);
    }

    let [s, t] = source_input.endpoints;
    let (initial, rest) = storage.slots.split_at_mut(5);
    let (complex, rest) = rest.split_at_mut(112);
    let (cross, rest) = rest.split_at_mut(8);
    let (products, sign) = rest.split_at_mut(6);
    let [s_factor, t_factor, m_factor, ratio, offset] = array_mut(initial)?;
    let mut scratch = AlgebraWork {
        ops: FieldArithmetic {
            workspace: &mut storage.arithmetic,
            cancel,
        },
        products: array_mut(products)?,
        sign: array_mut(sign)?,
    };
    let points = [
        decompose(s, s_factor.reborrow(), ratio.reborrow(), &mut scratch.ops)?,
        decompose(t, t_factor.reborrow(), ratio.reborrow(), &mut scratch.ops)?,
        decompose(
            candidate,
            m_factor.reborrow(),
            ratio.reborrow(),
            &mut scratch.ops,
        )?,
    ];
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    let (roots, masks, width) = point_basis(&points, &zero, cancel)?;
    let roots = &roots[..width];
    let mut chunks = complex.chunks_exact_mut(16);
    let mut table = || ComplexTable::new(chunks.next().expect("七个定长复数组已分区"), width);
    let [
        mut u,
        mut point,
        mut z,
        mut w,
        mut left,
        mut right,
        mut staging,
    ] = [
        table()?,
        table()?,
        table()?,
        table()?,
        table()?,
        table()?,
        table()?,
    ];
    let mut cross = RadicalTable::new(slots(cross)?, width)?;
    let circle = source_input.circle;
    let center = [circle.h, circle.k];
    u.point(&points[0], center, masks[0], true, offset, &mut scratch.ops)?;
    for (index, output) in [(1, &mut z), (2, &mut w)] {
        // t 和候选可有不同根基；同一输入暂存必须先恢复为零，而不能残留前次掩码。
        if index == 2 && masks[1] != 0 {
            point.re.set(masks[1], &zero, cancel)?;
            point.im.set(masks[1], &zero, cancel)?;
        }
        point.point(
            &points[index],
            center,
            masks[index],
            false,
            offset,
            &mut scratch.ops,
        )?;
        output.multiply(&point, &u, roots, scratch.products, &mut scratch.ops)?;
        for column in [&mut output.re, &mut output.im] {
            column.divide_by_rational(circle.radius_squared, offset, &mut scratch.ops)?;
        }
    }
    let [left_count, right_count] = counts;
    let (mut lhs, mut rhs) = (TurnCount::new(left_count), TurnCount::new(right_count));
    let direction = source_input.direction;
    power(
        &w,
        b,
        direction,
        roots,
        &mut left,
        &mut staging,
        &mut cross,
        &mut lhs,
        &mut scratch,
    )?;
    power(
        &z,
        a,
        direction,
        roots,
        &mut right,
        &mut staging,
        &mut cross,
        &mut rhs,
        &mut scratch,
    )?;
    if compare_natural(&lhs.value(cancel)?, &rhs.value(cancel)?, cancel)? != Ordering::Equal {
        return Ok(false);
    }
    Ok(
        phase_order::compare(&left, &right, direction, roots, &mut cross, &mut scratch)?
            == Ordering::Equal,
    )
}
