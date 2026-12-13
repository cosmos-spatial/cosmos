//! 显式有理行程点的受检定宽路径。只在全部运算均精确且可表示时给出次序。

use super::{Measure, Source, arithmetic::Checked, distance};
use crate::{ClearanceFootKind, ClearanceSupport};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// @brief 先尝试在 i128 内计算同一正分母距离比较，未知时由调用侧用原始输入走完整实根路径。
/// @pre 源参数、支撑和分类前件同 compare_distance。输入值仅在本次同步调用内使用。
/// @post Some 为精确结论，None 仅表示形态未覆盖或定宽不足。取消与合同错误原样传播。
/// @complexity 定长的受检整数运算，无暂存申请，无跨调用状态。
pub fn try_fixed_distance(
    source: Source, left: (ClearanceSupport, ClearanceFootKind), right: Measure,
    cancel: CancellationToken<'_>,
) -> Result<Option<Ordering>> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if distance::beyond_limit(right) { return Ok(Some(Ordering::Less)); }
    let Some((xy,d)) = coordinates(source) else { return Ok(None); };
    match distance::evaluate(&mut Checked, xy, d, left, right) {
        Ok(order) => Ok(Some(order)),
        // 这里尚未接触账目或根式工作区。此分支只接收 Checked 的局部整数溢出。
        Err(err) if err.code == ErrorCode::RepresentationCapacityExceeded => Ok(None),
        Err(err) => Err(err),
    }
}

// 只接受形式上明确的有理数。不能从近似值或根的编码相等猜测可约性。
pub(super) fn coordinates(source: Source) -> Option<([i128; 2], i128)> {
    match source {
        Source::Line([a,b], t)
            if t.branch == 0 && t.d > 0 && t.square == crate::segment_profile::Square::integer(0) =>
        {
            let [a,b] = [a,b].map(|p| [i128::from(p.x()),i128::from(p.y())]);
            let axis = |i: usize| {
                let base = a[i].checked_mul(t.d)?;
                base.checked_add((b[i]-a[i]).checked_mul(t.n)?)
            };
            Some(([axis(0)?,axis(1)?],t.d))
        }
        Source::Circular { center, u, w, root } => {
            let f = root.form;
            if root.branch != 0 || f.h != 0 || f.a != 0 || f.b == 0 { return None; }
            // t=−c/(2b)，按 b 的符号同时调整分子和分母。
            let n = if f.b > 0 { f.c.checked_neg()? } else { f.c };
            let d = f.b.checked_abs()?.checked_mul(2)?;
            let (nn,dd) = (n.checked_mul(n)?,d.checked_mul(d)?);
            let denom = dd.checked_add(nn)?;
            let cos = dd.checked_sub(nn)?;
            let sin = d.checked_mul(n)?.checked_mul(2)?;
            let axis = |i: usize| {
                let base = center[i].checked_mul(denom)?;
                let along = base.checked_add(u[i].checked_mul(cos)?)?;
                along.checked_add(w[i].checked_mul(sin)?)
            };
            Some(([axis(0)?,axis(1)?],denom))
        }
        _ => None,
    }
}
