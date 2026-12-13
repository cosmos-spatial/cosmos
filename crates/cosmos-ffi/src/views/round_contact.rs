//! 普通交的余曲和孤点来源。行号始终属于当前报告及指定维度。
use super::{Object, Scalar, Shape, bridge::{self, GridScalar}, round_trace::{curve_scalar, fields}};
use crate::{abi::Handle, status::{ARGUMENT, HANDLE, RANGE, Result, kernel}};
use cosmos_api::{RegionIntersectionDimension, RoundIntersectionTrace};

pub(super) const CURVE_TABLE: u32 = 17;
pub(super) const POINT_TABLE: u32 = 18;
const POINT: u32 = 3;

#[repr(C)]
pub(crate) struct Contact {
    coordinates: [Scalar; 4],
    carrier: [Scalar; 3],
    left_count: u64,
    right_count: u64,
    kind: u32,
    reserved: u32,
}

pub(super) fn shape(trace: &RoundIntersectionTrace) -> Result<Shape> {
    use RegionIntersectionDimension::{Area, Curve, Empty, Point};
    let dimension = match trace.dimension() { Area => 2, Curve => 1, Point => 0, Empty => -1 };
    Ok(Shape {
        kind: 31, dimension, points: trace.point_count() as u64, edges: trace.curve_count() as u64,
        walks: bridge::round_contact_walk_count(trace).map_err(kernel)? as u64, components: 0,
    })
}

fn report(object: &Object) -> Result<&RoundIntersectionTrace> {
    let Object::RoundIntersectionTrace(trace) = object else { return Err(HANDLE); };
    Ok(trace)
}

/// 按维度各自从零读行。曲段与其精确载体直接借自同一余曲，点行仅签发两个坐标。
/// 常数次定位与一次标量视图解码。移交普通交时报告定位符随之失效。
pub(crate) fn record(object: &Object, owner: Handle, dimension: i32, row: u64) -> Result<Contact> {
    let trace = report(object)?;
    let i = usize::try_from(row).map_err(|_| RANGE)?;
    let (coordinates, carrier, kind, left, right) = match dimension {
        1 => {
            let c = trace.curve(i).ok_or(RANGE)?;
            // 两表各自从零索引。标量行的低位重复记录维度，单改表号不能借到另一行。
            let tagged = row.checked_mul(2).ok_or(RANGE)? | 1;
            let (xy, carrier, kind) = fields(owner, CURVE_TABLE, tagged, c.geometry)?;
            (xy, carrier, kind, c.left, c.right)
        }
        0 => {
            let p = trace.point(i).ok_or(RANGE)?;
            let row = row.checked_mul(2).ok_or(RANGE)?;
            let xy = [0, 1].map(|field| Scalar { owner, row, table: POINT_TABLE, field });
            ([xy[0], xy[1], Scalar::default(), Scalar::default()], [Scalar::default(); 3], POINT, p.left, p.right)
        }
        _ => return Err(ARGUMENT),
    };
    Ok(Contact {
        coordinates, carrier, left_count: left.len() as u64, right_count: right.len() as u64, kind, reserved: 0,
    })
}

/// 每列按本批原号升序保存。只借用本行，避免展开左右来源的笛卡尔积。
pub(crate) fn sources(object: &Object, dimension: i32, row: u64, side: u32) -> Result<&[u32]> {
    let trace = report(object)?;
    let i = usize::try_from(row).map_err(|_| RANGE)?;
    let columns = match dimension {
        1 => { let c = trace.curve(i).ok_or(RANGE)?; [c.left, c.right] }
        0 => { let p = trace.point(i).ok_or(RANGE)?; [p.left, p.right] }
        _ => return Err(ARGUMENT),
    };
    columns.get(side as usize).copied().ok_or(ARGUMENT)
}

pub(super) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let trace = report(object)?;
    let i = usize::try_from(loc.row >> 1).map_err(|_| RANGE)?;
    match loc.table {
        CURVE_TABLE if loc.row & 1 == 1 => curve_scalar(trace.curve(i).ok_or(RANGE)?.geometry, loc.field),
        POINT_TABLE if loc.row & 1 == 0 => {
            let point = trace.point(i).ok_or(RANGE)?;
            point.coordinates.get(loc.field as usize).copied().map(GridScalar::General).ok_or(RANGE)
        }
        _ => Err(RANGE),
    }
}
