//! 有理圆方程的三列消元及矛盾行的逆序追溯。

use crate::{CircleContradiction, point_formula::zero};
use cosmos_foundation::Result;
use cosmos_numeric::{FieldArithmetic, FieldCell, IntegerSign, RationalSlot, field_integer};

/// 每行按 D、E、F、b 排列，空的有理根项行为零约束。
pub(super) type Rows<'a> = [[FieldCell<'a>; 4]; 6];

pub(super) struct Elimination {
    pub(super) pivots: [Option<usize>; 3],
    pub(super) contradiction: Option<usize>,
}

/// 选原行身份作为主元，不交换行。每列至多一个主元，消去其余行的该列系数。
/// 同一轮的倍数按原行保存，矛盾时可逆序恢复组合，不维护完整随行证据矩阵。
pub(super) fn reduce(
    rows: &mut Rows<'_>,
    multipliers: &mut [[FieldCell<'_>; 6]; 3],
    [factor, product, difference]: [&mut RationalSlot<'_>; 3],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Elimination> {
    let cancel = ops.cancel;
    let empty = field_integer(IntegerSign::Zero, &[], cancel)?;
    let mut pivots = [None; 3];
    for col in 0..3 {
        let mut selected = None;
        for (i, row) in rows.iter().enumerate() {
            if !pivots.contains(&Some(i)) && !zero(&row[col].value(cancel)?) {
                selected = Some(i);
                break;
            }
        }
        let Some(index) = selected else {
            continue;
        };
        pivots[col] = Some(index);
        let (before, rest) = rows.split_at_mut(index);
        let (pivot, after) = rest.split_first_mut().expect("主元行来自现有矩阵");
        let divisor = pivot[col].value(cancel)?;
        for (i, row) in before
            .iter_mut()
            .enumerate()
            .chain((index + 1..).zip(after))
        {
            let entry = row[col].value(cancel)?;
            if zero(&entry) {
                continue;
            }
            let k = ops.div(&entry, &divisor, factor.reborrow())?;
            multipliers[col][i].assign(&k, cancel)?;
            // 即便 col 之前还有未选主元的列，也按完整四列更新，绑定真实证据行。
            for (j, (left, right)) in row.iter_mut().zip(pivot.iter()).enumerate() {
                if j == col {
                    // k 正是本列被消元项除以主元，精确差在此必为零。
                    left.assign(&empty, cancel)?;
                    continue;
                }
                let term = right.value(cancel)?;
                if zero(&term) {
                    continue;
                }
                let scaled = ops.mul(&k, &term, product.reborrow())?;
                let value = ops.sub(&left.value(cancel)?, &scaled, difference.reborrow())?;
                left.assign(&value, cancel)?;
            }
        }
    }
    let mut contradiction = None;
    for (i, row) in rows.iter().enumerate() {
        let [a, b, c, rhs] = row;
        if zero(&a.value(cancel)?)
            && zero(&b.value(cancel)?)
            && zero(&c.value(cancel)?)
            && !zero(&rhs.value(cancel)?)
        {
            contradiction = Some(i);
            break;
        }
    }
    Ok(Elimination {
        pivots,
        contradiction,
    })
}

/// 将矛盾行的单位观察子依次右乘逆序的已执行行变换，得到原行组合 w。
/// 所有整数索引仅在固定六行三列内，已完成证据的借用只依赖 output。
pub(super) fn witness<'o>(
    row: usize,
    pivots: [Option<usize>; 3],
    multipliers: &[[FieldCell<'_>; 6]; 3],
    mut weights: [FieldCell<'_>; 6],
    [product, difference]: [&mut RationalSlot<'_>; 2],
    output: [RationalSlot<'o>; 6],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<CircleContradiction<'o>> {
    let cancel = ops.cancel;
    let one = field_integer(IntegerSign::Positive, &[1], cancel)?;
    weights[row].assign(&one, cancel)?;
    for (selected, factors) in pivots.into_iter().zip(multipliers).rev() {
        let Some(pivot) = selected else {
            continue;
        };
        for (i, factor) in factors.iter().enumerate() {
            if i == pivot {
                continue;
            }
            let coefficient = weights[i].value(cancel)?;
            let m = factor.value(cancel)?;
            if zero(&m) || zero(&coefficient) {
                continue;
            }
            let mv = ops.mul(&coefficient, &m, product.reborrow())?;
            let value = ops.sub(&weights[pivot].value(cancel)?, &mv, difference.reborrow())?;
            weights[pivot].assign(&value, cancel)?;
        }
    }
    let mut exported = core::array::from_fn(|_| None);
    for (i, (weight, slot)) in weights.iter().zip(output).enumerate() {
        exported[i] = Some(weight.value(cancel)?.copy_to(slot, cancel)?);
    }
    Ok(CircleContradiction {
        weights: exported.map(|v| v.expect("六个证据槽全部完成")),
    })
}
