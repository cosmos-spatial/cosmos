//! 标量按行进方向定位。同一规范行的两次相反经过具有不同的首尾坐标。
use super::{GridScalar, Handle, Object, Scalar, round_trace};
use crate::status::{HANDLE, RANGE, Result};
use cosmos_api::{AlgebraicBoundaryPieceView, WireSourceVisit};
use std::mem::size_of;

pub(crate) const TABLE: u32 = 21;

// 包括声明块查找、行表与归属解码和交换首尾时同时存活的解析借用。
pub(crate) const VISIT_CONTROL: u64 = size_of::<(
    [Option<WireSourceVisit<'static>>; 5], [AlgebraicBoundaryPieceView<'static>; 4],
    [cosmos_api::RegionComponentLocation<'static>; 12], [usize; 80], [u64; 12],
)>() as u64;

pub(crate) fn fields(
    owner: Handle, visit: u64, curve: AlgebraicBoundaryPieceView<'_>,
) -> Result<([Scalar; 4], [Scalar; 3], u32)> {
    round_trace::fields(owner, TABLE, visit, curve)
}

/// 通过完整经过号重借本次解析曲线，不把来源或规范行号当作标量的行号。
pub(super) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let Object::WireVisits(report) = object else { return Err(HANDLE); };
    let row = report.get(usize::try_from(loc.row).map_err(|_| RANGE)?).ok_or(RANGE)?;
    round_trace::curve_scalar(row.curve, loc.field)
}
