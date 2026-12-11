//! 只访问同时满足两轴覆盖与原圆方程的候选对。

use super::{
    super::{invariant, midpoint_coordinates::reverse_branch},
    root_order::{RootOrder, sorted},
};
use crate::{overlap_preflight::observe, point_formula::zero};
use cosmos_foundation::Result;
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, field_integer,
};
use cosmos_polynomial::{RootCandidate, Roots};
use core::cmp::Ordering;

/// Y 根经真值排序。反转负区后，两半区的平方分别严格递增。
/// 对每个 X 求剩余平方，只访问两次二分命中，零属于非负区且只出现一次。
/// @return 回调要求早停时为 true，否则全部 X 和两半区均已排除或访问。
/// @complexity O(n_y log(n_y+1)+n_x log(n_y+1)) 次比较，命中至多 2min(n_x,n_y)。
pub(super) fn visit_circle_pairs(
    x: &Roots<'_>,
    y: &Roots<'_>,
    rho: &RationalRef<'_, '_>,
    index: &mut [usize],
    storage: &mut FieldStorage<'_, 6>,
    order: &mut RootOrder<'_, '_>,
    mut visit: impl FnMut(
        &RootCandidate<'_>,
        &RootCandidate<'_>,
        &mut RootOrder<'_, '_>,
    ) -> Result<bool>,
) -> Result<bool> {
    let cancel = order.cancel;
    let index = sorted(y, index, order)?;
    let zero = RootCandidate {
        center: field_integer(IntegerSign::Zero, &[], cancel)?,
        radicand: None,
        branch: None,
    };
    let cut = lower_bound(index.len(), |i| order.cmp(&y.get(index[i], cancel)?, &zero))?;
    let (negative, positive) = index.split_at(cut);
    let [t0, t1, y0, y1, p, q] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    for i in 0..x.len() {
        observe(cancel)?;
        let value = x.get(i, cancel)?;
        let tau = square(
            &value,
            Some(rho),
            [t0.reborrow(), t1.reborrow()],
            [p, q],
            &mut ops,
        )?;
        if order.cmp(&tau, &zero)? == Ordering::Less {
            continue;
        }
        for (half, reverse) in [(negative, true), (positive, false)] {
            let key = |i| half[if reverse { half.len() - 1 - i } else { i }];
            let mut compare = |index: usize| {
                let root = y.get(key(index), cancel)?;
                let power = square(
                    &root,
                    None,
                    [y0.reborrow(), y1.reborrow()],
                    [p, q],
                    &mut ops,
                )?;
                order.cmp(&power, &tau)
            };
            let at = lower_bound(half.len(), &mut compare)?;
            // 直接核下邻界以及上端候选，空半区与末端由穷尽界解释。
            if at > 0 && compare(at - 1)? != Ordering::Less {
                return Err(invariant());
            }
            if at < half.len() {
                match compare(at)? {
                    Ordering::Less => return Err(invariant()),
                    Ordering::Greater => (),
                    Ordering::Equal => {
                        let matched = y.get(key(at), cancel)?;
                        if visit(&value, &matched, order)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
    }
    Ok(false)
}

fn lower_bound(len: usize, mut compare: impl FnMut(usize) -> Result<Ordering>) -> Result<usize> {
    let (mut lo, mut hi) = (0, len);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if compare(mid)? == Ordering::Less {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

fn square<'o>(
    point: &RootCandidate<'_>,
    complement: Option<&RationalRef<'_, '_>>,
    [c, d]: [RationalSlot<'o>; 2],
    [first, second]: [&mut RationalSlot<'_>; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RootCandidate<'o>> {
    let cancel = ops.cancel;
    let a = &point.center;
    let a2 = ops.mul(a, a, first.reborrow())?;
    let add;
    let constant = if let Some(b) = &point.radicand {
        add = ops.add(&a2, b, second.reborrow())?;
        &add
    } else {
        &a2
    };
    let center = if let Some(radius) = complement {
        ops.sub(radius, constant, c)?
    } else {
        constant.copy_to(c, cancel)?
    };
    if zero(a) {
        return Ok(RootCandidate {
            center,
            radicand: None,
            branch: None,
        });
    }
    let (radicand, branch) = match (&point.radicand, point.branch) {
        (None, None) => (None, None),
        (Some(b), Some(branch)) => {
            let scaled = ops.mul(&a2, b, second.reborrow())?;
            let four = field_integer(IntegerSign::Positive, &[4], cancel)?;
            let radical = ops.mul(&scaled, &four, d)?;
            let negative_center = matches!(a.numerator().sign(), IntegerSign::Negative);
            let flip = negative_center != complement.is_some();
            let branch = if flip { reverse_branch(branch) } else { branch };
            (Some(radical), Some(branch))
        }
        _ => return Err(invariant()),
    };
    Ok(RootCandidate {
        center,
        radicand,
        branch,
    })
}
