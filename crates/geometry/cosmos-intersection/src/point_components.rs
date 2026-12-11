//! 合法单点的共同二次根基分解。

use crate::{PointInput, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, field_integer,
    same_rational,
};

/// P=a+v√d 的借用式系数。分解只证明两枚受检坐标在共同二次域中。
/// 有理点没有根内数，两系数均为规范零。非有理点选择 x、y 顺序的首个根基。
pub struct PointComponents<'a, 'n, 'd, 'o> {
    pub(crate) center: [&'a RationalRef<'n, 'd>; 2],
    pub(crate) radicand: Option<&'a RationalRef<'n, 'd>>,
    pub(crate) coefficients: [RationalRef<'o, 'o>; 2],
}

impl<'a, 'n, 'd, 'o> PointComponents<'a, 'n, 'd, 'o> {
    /// 借出原坐标的有理中心，顺序 x、y。
    pub fn center(&self) -> [&'a RationalRef<'n, 'd>; 2] {
        self.center
    }

    /// 借出已核对的共同正非平方根内数。有理点返回 None。
    pub fn radicand(&self) -> Option<&'a RationalRef<'n, 'd>> {
        self.radicand
    }

    /// 借出基下的有理系数，顺序 x、y。有理点的两个系数均为零。
    pub fn coefficients(&self) -> &[RationalRef<'o, 'o>; 2] {
        &self.coefficients
    }
}

/// 将受检二次坐标重借为同一根基的两组系数，核实整个点域。
/// 单个无理坐标及相同根内数无需换基。不同根内数精确检查正有理根比例。
/// 不共域为 ContractMismatch；暂存容量及取消单独返回。无分配或输入写入。
/// K 为最大有理分量位长，最坏时间 O(K³)，暂存 O(K) 位。结果只借输入和 factor。
pub fn decompose_point<'a, 'n, 'd, 'o>(
    point: PointInput<'a, 'n, 'd>,
    factor: RationalSlot<'o>,
    storage: &mut FieldStorage<'_, 1>,
    cancel: CancellationToken<'_>,
) -> Result<PointComponents<'a, 'n, 'd, 'o>> {
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    decompose(point, factor, storage.slots[0].reborrow(), &mut ops)
}

pub(crate) fn decompose<'a, 'n, 'd, 'o>(
    point: PointInput<'a, 'n, 'd>,
    factor: RationalSlot<'o>,
    ratio: RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<PointComponents<'a, 'n, 'd, 'o>> {
    let cancel = ops.cancel;
    observe(cancel)?;
    let [x, y] = [point.x, point.y];
    let (dx, dy) = (x.radicand(), y.radicand());
    let vx = sign_unit(x.sign(), cancel)?;
    let vy = match (dx, dy) {
        (Some(d), Some(e)) if !same_rational(d, e, cancel)? => {
            let value = ops
                .rebase(e, d, factor, ratio)?
                .ok_or_else(|| Error::new(ErrorCode::ContractMismatch))?;
            if matches!(y.sign(), IntegerSign::Negative) {
                value.into_negated()
            } else {
                value
            }
        }
        _ => sign_unit(y.sign(), cancel)?,
    };
    Ok(PointComponents {
        center: [x.center(), y.center()],
        radicand: dx.or(dy),
        coefficients: [vx, vy],
    })
}

fn sign_unit(
    sign: IntegerSign,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'static, 'static>> {
    let magnitude: &[u32] = if matches!(sign, IntegerSign::Zero) {
        &[]
    } else {
        &[1]
    };
    field_integer(sign, magnitude, cancel)
}
