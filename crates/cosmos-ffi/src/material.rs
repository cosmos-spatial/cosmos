use crate::{context::Context, object::Object, status::{HANDLE, Result, kernel}};
use cosmos_api::bridge::{self, MaterialBooleanOperation};

/// 已发布对象按各自的材料、支撑、点集或闭投影合同参与运算。
pub(crate) fn boolean(
    context: &Context, left: &Object, right: &Object, op: MaterialBooleanOperation, control: u64,
) -> Result<Object> {
    use MaterialBooleanOperation::{Difference, Intersection, Union};
    use Object::{AlgebraicRegion, PointSet, Projection, Region, Wire};
    let outer = || {
        context.has_room()?;
        context.outer(left.borrowed(Some(right))?, control)
    };
    match (left, right) {
        (Object::AlgebraicProjection(a), Object::AlgebraicProjection(b)) if matches!(op, Union | Intersection) => {
            context.outer(0, control)?;
            if op == Union {
                bridge::algebraic_projection::unite(a, b, outer()?, context.cancel())
            } else {
                bridge::algebraic_projection::intersect(a, b, outer()?, context.cancel())
            }.map(Object::AlgebraicProjection)
        }
        (Projection(a), Projection(b)) if matches!(op, Union | Intersection) => {
            context.outer(0, control)?;
            if op == Union {
                bridge::unite_projections(a, b, outer()?, context.cancel()).map(Projection)
            } else {
                bridge::intersect_projections(a, b, outer()?, context.cancel()).map(Projection)
            }
        }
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
        (Wire(wire), AlgebraicRegion(region)) | (AlgebraicRegion(region), Wire(wire))
            if op == Intersection || (op == Difference && matches!(left, Wire(_))) =>
        {
            context.outer(0, control)?;
            bridge::clip_algebraic(wire, region, op == Difference, outer()?, context.cancel())
                .map(Object::ErosionCurves)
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
