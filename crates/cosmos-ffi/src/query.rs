//! 查询报告的冻结视图和按值精确标量定位。
use crate::{
    object::Object, status::{HANDLE, RANGE, Result, kernel},
    views::Scalar,
};
use cosmos_api::{NearestArc, bridge::{self, GridScalar}};

pub(crate) const NEAREST_DISTANCE: u32 = 3;
pub(crate) const NEAREST_POINT: u32 = 4;
pub(crate) const NEAREST_ARC: u32 = 5;
pub(crate) const PROJECTION_INTERVAL: u32 = 6;
pub(crate) const PROJECTION_FRAME: u32 = 7;

pub(crate) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let row = loc.row as usize;
    let field = loc.field as usize;
    let value = match loc.table {
        NEAREST_DISTANCE if field == 0 => {
            let Object::Nearest(result) = object else { return Err(HANDLE); };
            result.get(row).and_then(|record| record.nearest).ok_or(RANGE)?.squared_distance
        }
        NEAREST_POINT => {
            let Object::Nearest(result) = object else { return Err(HANDLE); };
            result.point(row, field / 2).map_err(kernel)?.0[field % 2]
        }
        NEAREST_ARC => {
            let Object::Nearest(result) = object else { return Err(HANDLE); };
            let NearestArc::Arc { start, end } = result.arc(row, field / 4).map_err(kernel)? else { return Err(RANGE); };
            [start, end][field % 4 / 2].0[field % 2]
        }
        PROJECTION_INTERVAL if field < 2 => {
            let Object::Projection(result) = object else { return Err(HANDLE); };
            let interval = result.interval(row).ok_or(RANGE)?;
            [interval.start, interval.end][field]
        }
        PROJECTION_FRAME if row == 0 && field < 4 => {
            let Object::Projection(result) = object else { return Err(HANDLE); };
            let frame = result.frame().map_err(kernel)?;
            let value = [frame.origin, frame.direction][field / 2][field % 2];
            return Ok(GridScalar::rational(value.into()));
        }
        _ => return Err(RANGE),
    };
    Ok(bridge::region_scalar(value))
}
