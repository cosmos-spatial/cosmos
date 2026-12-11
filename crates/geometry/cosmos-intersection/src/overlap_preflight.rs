//! 先核完整幅值、H/E 和真实载体，再允许资格检查写工作区。
use crate::{PointInput, SameCarrierOverlapCapacity};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RationalRef;

pub(crate) fn preflight(
    carriers: &[&RationalRef<'_, '_>],
    points: [PointInput<'_, '_, '_>; 4],
    workspace: &[u32],
    capacity: &SameCarrierOverlapCapacity,
) -> Result<()> {
    if workspace.len() < capacity.workspace_layout().capacity()
        || carriers
            .iter()
            .any(|r| bits(r) > capacity.carrier_max_bits())
    {
        return Err(invalid());
    }
    check_endpoint_bits(points, capacity.endpoint_max_bits())
}

/// 两入口共用独立 E 前件；只扫描只读描述，不进行数值运算或写入。
pub(crate) fn check_endpoint_bits<const N: usize>(
    points: [PointInput<'_, '_, '_>; N],
    endpoint_bits: u64,
) -> Result<()> {
    for p in points {
        if !endpoint_fits(p, endpoint_bits) { return Err(invalid()); }
    }
    Ok(())
}

/// 只检查两坐标的实际分量位长，调用者决定许可不足的错误合同。
pub(crate) fn endpoint_fits(point: PointInput<'_, '_, '_>, limit: u64) -> bool {
    [point.x, point.y].into_iter().all(|scalar| {
        bits(scalar.center()) <= limit && scalar.radicand().is_none_or(|r| bits(r) <= limit)
    })
}
pub(crate) fn bits(value: &RationalRef<'_, '_>) -> u64 {
    value
        .numerator()
        .magnitude()
        .bit_len()
        .max(value.denominator().bit_len())
}
pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        Err(Error::new(ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
pub(crate) fn invalid() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
