//! 内部覆盖的真实共轭轨道与精确槽数上界。

use super::super::{ArcInput, short};
use crate::{PointInput, point_formula::zero};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RadicalTable, RationalRef, field_integer,
    same_rational,
};

pub(super) fn root<'a, 'n, 'd>(point: PointInput<'a, 'n, 'd>) -> Option<&'a RationalRef<'n, 'd>> {
    point.x.radicand().or(point.y.radicand())
}

/// 按实际端点域确定投影次数上界。只有经真实见证换基才把两个无理端点视为同域。
pub(super) fn multiplier(
    source: &ArcInput<'_, '_, '_>,
    scratch: &mut FieldStorage<'_, 4>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let [first, second] = source.endpoints.map(root);
    match (first, second) {
        (None, None) => Ok(1),
        (Some(a), Some(b)) => {
            if same_rational(a, b, cancel)? {
                return Ok(2);
            }
            let mut ops = FieldArithmetic {
                workspace: &mut scratch.arithmetic,
                cancel,
            };
            let [factor, ratio, ..] = &mut scratch.slots;
            Ok(
                if ops
                    .rebase(b, a, factor.reborrow(), ratio.reborrow())?
                    .is_some()
                {
                    2
                } else {
                    4
                },
            )
        }
        _ => Ok(2),
    }
}

pub(super) fn coefficient_count(b: usize, multiplier: usize) -> Result<usize> {
    b.checked_mul(multiplier)
        .and_then(|n| n.checked_add(1))
        .ok_or_else(short)
}

/// Some(0) 为常数轨道。Some(j>0) 表示唯一活跃根式项。多个活跃掩码保留完整覆盖。
pub(super) fn single(
    image: &RadicalTable<'_>,
    k: usize,
    cancel: CancellationToken<'_>,
) -> Result<Option<usize>> {
    let mut active = 0;
    for j in 1..1 << k {
        if !zero(&image.coefficient(j, cancel)?) {
            if active != 0 {
                return Ok(None);
            }
            active = j;
        }
    }
    Ok(Some(active))
}

pub(super) fn scale_two(
    negate: bool,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'static, 'static>> {
    field_integer(
        if negate {
            IntegerSign::Negative
        } else {
            IntegerSign::Positive
        },
        &[2],
        cancel,
    )
}
