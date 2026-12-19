use super::{CONTROL, Opaque, work, disjoint, span, with_input};
use crate::{
    abi::{Contour, Fragment, Handle, MAX_FRAGMENTS, Point},
    object::Object,
    region,
    status::{LIMIT, Status, kernel},
};
use cosmos_api::bridge::{self, MaterialBooleanOperation};

/// Safety：C 头约定的有效独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_rectangle(
    ctx: *mut Opaque,
    lower: Point,
    upper: Point,
    out: *mut Handle,
) -> Status {
    // Safety：遵循 C 入口前件。确认输出尺寸后才写，未提交的值由 Rust 销毁。
    unsafe {
        work(ctx, |context| {
            span(out, 1)?;
            context.has_room()?;
            let outer = context.outer(0, CONTROL)?;
            let result = bridge::rectangle(lower.into(), upper.into(), outer, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::Region(result), CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：C 头约定的上下文、输出和两段已初始化的只读数组。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_region(
    ctx: *mut Opaque,
    fragments: *const Fragment,
    fragment_count: u32,
    contours: *const Contour,
    contour_count: u32,
    out: *mut Handle,
) -> Status {
    // Safety：C 前件保证实际可读写性。先校验三段范围、对齐和互不交叠。
    unsafe {
        work(ctx, |context| {
            let fragment_count = fragment_count as usize;
            let contour_count = contour_count as usize;
            if fragment_count > MAX_FRAGMENTS || contour_count > MAX_FRAGMENTS {
                return Err(LIMIT);
            }
            let fragment_span = span(fragments, fragment_count)?;
            let contour_span = span(contours, contour_count)?;
            let out_span = span(out, 1)?;
            disjoint(&fragment_span, &contour_span)?;
            disjoint(&fragment_span, &out_span)?;
            disjoint(&contour_span, &out_span)?;
            context.has_room()?;
            let result = with_input(fragments, fragment_count, |fragments| {
                with_input(contours, contour_count, |contours| {
                    region::build(context, fragments, contours, None, CONTROL)
                })
            })?;
            out.write(context.publish_work(Object::Region(result), CONTROL)?);
            Ok(())
        })
    }
}

// 闭投影及解析线面裁剪单独计入输出控制，直到注册。保留旧组合的控制合同。
fn boolean_control(left: &Object, right: &Object, op: MaterialBooleanOperation) -> u64 {
    use MaterialBooleanOperation::{Difference, Intersection, Union};
    use Object::{AlgebraicRegion, Projection, Wire};
    match (left, right, op) {
        (Projection(_), Projection(_), Union | Intersection)
        | (Object::AlgebraicProjection(_), Object::AlgebraicProjection(_), Union | Intersection) => {
            CONTROL + size_of::<Handle>() as u64
        }
        (Wire(_), AlgebraicRegion(_), Intersection | Difference)
        | (AlgebraicRegion(_), Wire(_), Intersection) => {
            CONTROL + size_of::<(Handle, [cosmos_api::Result<cosmos_api::ErosionCurves>; 3])>() as u64
        }
        _ => CONTROL,
    }
}

macro_rules! boolean_entry {
    ($name:ident, $operation:ident) => {
        /// Safety：C 头约定的有效独占上下文及可写输出。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque,
            a: Handle,
            b: Handle,
            out: *mut Handle,
        ) -> Status {
            // Safety：C 前件保证独占上下文及可写输出。对象句柄均校验后才借出。
            unsafe {
                work(ctx, |context| {
                    super::advanced::output(ctx, out)?;
                    let left = context.get(a)?;
                    let right = context.get(b)?;
                    let op = MaterialBooleanOperation::$operation;
                    let control = boolean_control(left, right, op);
                    let result = crate::material::boolean(context, left, right, op, control)?;
                    out.write(context.publish_work(result, control)?);
                    Ok(())
                })
            }
        }
    };
}

boolean_entry!(cosmos_v1_union, Union);
boolean_entry!(cosmos_v1_intersection, Intersection);
boolean_entry!(cosmos_v1_difference, Difference);
boolean_entry!(cosmos_v1_xor, SymmetricDifference);
