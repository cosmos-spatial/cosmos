//! C 查询入口共用现有上下文、只读借用及失败原子输出。
mod algebraic_projection;
mod component_locations;
mod wire_visits;
mod seed_selection;
mod location;
mod nearest;
mod projection_pair;
mod projection_width;
mod relation;
mod region_ops;
mod scene;
mod result;

use super::{CONTROL, Opaque, disjoint, span};
use crate::{abi::Point, context::Context, status::{ALLOCATION, LIMIT, Result, kernel}};
use std::{mem::size_of, ops::Range};

const QUERY_CONTROL: u64 = CONTROL + size_of::<(
    [cosmos_api::bridge::RationalInputLimbs<'_>; 32], [crate::views::Scalar; 32],
    [cosmos_api::RegionCoordinate<'_>; 32], [cosmos_api::RegionPoint<'_>; 12],
    [Range<usize>; 24], [usize; 48], [Vec<u8>; 12],
)>() as u64;

pub(super) fn check_spans(ctx: *mut Opaque, spans: &[Range<usize>]) -> Result<()> {
    let context = span(ctx.cast::<Context>(), 1)?;
    for (i, item) in spans.iter().enumerate() {
        disjoint(&context, item)?;
        for other in &spans[..i] {
            disjoint(other, item)?;
        }
    }
    Ok(())
}

pub(super) fn operation(value: u32) -> Result<cosmos_api::RegionBooleanOperation> {
    use cosmos_api::RegionBooleanOperation as Operation;
    match value {
        0 => Ok(Operation::Union),
        1 => Ok(Operation::Intersection),
        2 => Ok(Operation::Difference),
        3 => Ok(Operation::SymmetricDifference),
        _ => Err(crate::status::ARGUMENT),
    }
}

pub(super) fn point(value: Point) -> Result<cosmos_api::Point> {
    cosmos_api::Point::try_from_i32(cosmos_api::RawPoint32::new(value.x, value.y)).map_err(kernel)
}

/// 先报价有效长度，再按实获容量核验。调用方负责传入同时活跃的借用和暂存。
pub(super) fn reserve<T>(context: &Context, count: usize, live: u64) -> Result<Vec<T>> {
    let bytes = count.checked_mul(size_of::<T>()).ok_or(LIMIT)? as u64;
    context.outer(0, live.checked_add(bytes).ok_or(LIMIT)?)?;
    let mut values = Vec::new();
    values.try_reserve_exact(count).map_err(|_| ALLOCATION)?;
    context.outer(0, live.checked_add(capacity_bytes(&values)).ok_or(LIMIT)?)?;
    Ok(values)
}

pub(super) fn capacity_bytes<T>(values: &Vec<T>) -> u64 {
    (values.capacity() * size_of::<T>()) as u64
}

pub(super) fn points(context: &Context, input: &[Point], live: u64) -> Result<Vec<cosmos_api::Point>> {
    let mut values = reserve(context, input.len(), live)?;
    for &p in input { context.check_cancel()?; values.push(point(p)?); }
    Ok(values)
}
