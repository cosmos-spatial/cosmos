use crate::{context::Context, object::Object, status::{HANDLE, Result, kernel}};
use cosmos_api::bridge::{self, MaterialBooleanOperation};

/// 已发布对象按各自的闭材料、闭支撑或 P0 点集合同参与正则运算。
pub(crate) fn boolean(
    context: &Context, left: &Object, right: &Object, op: MaterialBooleanOperation, control: u64,
) -> Result<Object> {
    use MaterialBooleanOperation::{Difference, Intersection};
    use Object::{AlgebraicRegion, PointSet, Region, Wire};
    let outer = || {
        context.has_room()?;
        context.outer(left.borrowed(Some(right))?, control)
    };
    match (left, right) {
        (Region(a), Region(b)) => bridge::boolean(a, b, op, outer()?, context.cancel()).map(Region),
        (PointSet(a), PointSet(b)) => bridge::point_boolean(a, b, op, outer()?, context.cancel_state()).map(PointSet),
        (Wire(a), Wire(b)) => bridge::wire_boolean(a, b, op, outer()?, context.cancel()).map(Wire),
        (AlgebraicRegion(a), AlgebraicRegion(b)) => {
            bridge::algebraic_boolean((a, b).into(), op, outer()?, context.cancel()).map(AlgebraicRegion)
        }
        (AlgebraicRegion(a), Region(b)) => {
            bridge::algebraic_boolean((a, b).into(), op, outer()?, context.cancel()).map(AlgebraicRegion)
        }
        (Region(a), AlgebraicRegion(b)) => {
            bridge::algebraic_boolean((a, b).into(), op, outer()?, context.cancel()).map(AlgebraicRegion)
        }
        (Wire(wire), Region(region)) if matches!(op, Intersection | Difference) => {
            bridge::clip(wire, region, matches!(op, Difference), outer()?, context.cancel()).map(Wire)
        }
        (Region(region), Wire(wire)) if matches!(op, Intersection) => {
            bridge::clip(wire, region, false, outer()?, context.cancel()).map(Wire)
        }
        _ => return Err(HANDLE),
    }
    .map_err(kernel)
}
