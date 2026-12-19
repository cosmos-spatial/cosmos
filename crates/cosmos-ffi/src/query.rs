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
pub(crate) const ALGEBRAIC_COEFFICIENT: u32 = 22;

// 帧与系数均按已核目录借读，无动态暂存。先准入端点、解码及按值标量的转换控制。
pub(crate) const PROJECTION_VIEW_CONTROL: u64 = std::mem::size_of::<(
    [cosmos_api::AlgebraicProjectedInterval<'_>; 4], [cosmos_api::AlgebraicProjectionFrameView<'_>; 4],
    [cosmos_api::AlgebraicMetricExpression<'_>; 6], [cosmos_api::AlgebraicProjectedScalar<'_>; 6],
    [crate::views::DistanceNode; 4], [usize; 40],
)>() as u64;

/// 所有入口均在 Windows x64 校验完整行号。只读借用不得离开 owner 的存活期。
pub(crate) fn projected_interval(object: &Object, row: u64) -> Result<cosmos_api::AlgebraicProjectedInterval<'_>> {
    let Object::AlgebraicProjection(value) = object else { return Err(HANDLE); };
    value.interval(usize::try_from(row).map_err(|_| RANGE)?).ok_or(RANGE)
}

pub(crate) fn parameter(object: &Object, row: u64, end: u32) -> Result<cosmos_api::AlgebraicProjectedScalar<'_>> {
    let interval = projected_interval(object, row)?;
    match end {
        0 => Ok(interval.start),
        1 => Ok(interval.end),
        _ => Err(RANGE),
    }
}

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
        ALGEBRAIC_COEFFICIENT => {
            let endpoint = parameter(object, loc.row / 2, (loc.row % 2) as u32)?;
            let Some(cosmos_api::AlgebraicMetricExpression::Rational(value)) = endpoint.expression(loc.field) else {
                return Err(RANGE);
            };
            return Ok(GridScalar::rational(crate::views::scalar::algebraic(value)));
        }
        PROJECTION_FRAME if row == 0 && field < 4 => {
            if let Object::AlgebraicProjection(result) = object {
                let frame = result.frame().map_err(kernel)?;
                let value = [frame.origin, frame.direction][field / 2][field % 2];
                return Ok(GridScalar::rational(crate::views::scalar::algebraic(value)));
            }
            let Object::Projection(result) = object else { return Err(HANDLE); };
            let frame = result.frame().map_err(kernel)?;
            let value = [frame.origin, frame.direction][field / 2][field % 2];
            return Ok(GridScalar::rational(value.into()));
        }
        _ => return Err(RANGE),
    };
    Ok(bridge::region_scalar(value))
}
