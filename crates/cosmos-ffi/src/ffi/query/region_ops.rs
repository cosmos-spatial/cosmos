mod coverage;
mod mixed;
mod section;

use super::{QUERY_CONTROL, capacity_bytes, check_spans, operation, reserve};
use crate::{
    abi::{Handle, MAX_POINTS, Rational},
    context::Context,
    ffi::{Opaque, work, span, with_input},
    object::Object,
    parts::Parts,
    status::{ARGUMENT, HANDLE, INTERNAL, LIMIT, Result, Status, kernel},
};
use cosmos_api::{IntegerSign, LineProjectionFrame, Region, RegionInstruction, RegionRef, RegionSimilarity,
    SimilarityOrientation, bridge::{self, MaterialBooleanOperation as Operation, RationalInputLimbs}};
use std::mem::{size_of, size_of_val};

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Step {
    operand: Handle,
    operation: u32,
    reserved: u32,
}

/// 仅供接受普通与代数材料的入口。原普通区域入口继续使用 get_region。
fn material(context: &Context, handle: Handle) -> Result<RegionRef<'_>> {
    context.get(handle)?.region_ref()
}

/// 混合链与分层选择统一转交有效行及几何借用。登记覆盖量只按物理并集移交，
/// 不能改变逻辑位置和权重。原始 C 行与转换表的容量余量继续留在外层。
fn mixed_outer<T>(context: &Context, handles: impl Iterator<Item = Handle>, rows: &Vec<T>, live: u64) -> Result<u64> {
    let (resident, covered) = context.region_batch_outer::<true>(
        handles, live.checked_add(capacity_bytes(rows)).ok_or(LIMIT)?,
    )?;
    resident.checked_sub(covered)
        .and_then(|v| v.checked_sub(size_of_val(rows.as_slice()) as u64)).ok_or(INTERNAL)
}

fn get_region(context: &Context, handle: Handle) -> Result<&Region> {
    let Object::Region(value) = context.get(handle)? else { return Err(HANDLE); };
    Ok(value)
}

/// Safety：独占上下文、已初始化的句柄目录及一份独占可写结果句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_boolean_many(
    ctx: *mut Opaque, op: u32, operands: *const Handle, count: u32, out: *mut Handle,
) -> Status {
    // Safety：转接和内核均在本次调用读取操作数。成功后只发布一个区域。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let op = operation(op)?;
            if op == Operation::Difference || (op == Operation::Intersection && count == 0) { return Err(ARGUMENT); }
            check_spans(ctx, &[span(operands, count)?, span(out, 1)?])?;
            context.has_room()?;
            let control = QUERY_CONTROL + size_of::<Handle>() as u64;
            let value = with_input(operands, count, |operands| {
                let source = size_of_val(operands) as u64;
                let mut inputs = reserve(context, count, control + source)?;
                for &operand in operands { context.check_cancel()?; inputs.push(get_region(context, operand)?); }
                let converted = size_of_val(inputs.as_slice()) as u64;
                let (outer, covered) = context.region_batch_outer::<false>(
                    operands.iter().copied(), control + source + capacity_bytes(&inputs),
                )?;
                // 内核将有效输入目录和几何计入借用。仅从外层移交这两段目录的实际前缀。
                bridge::boolean_many(&inputs, op, source + converted, outer - source - converted, covered, context.cancel()).map_err(kernel)
            })?;
            out.write(context.publish_work(Object::Region(value), control)?);
            Ok(())
        })
    }
}

/// Safety：独占上下文、与输出互斥的指令数组和一个活的区域种子。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_region_chain(
    ctx: *mut Opaque, seed: Handle, steps: *const Step, count: u32, out: *mut Handle,
) -> Status {
    // Safety：按提交顺序保留每个原指令，几何仅在同一次内核账目内处理。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            check_spans(ctx, &[span(steps, count)?, span(out, 1)?])?;
            context.has_room()?;
            let initial = get_region(context, seed)?;
            let control = QUERY_CONTROL + size_of::<Handle>() as u64;
            let value = with_input(steps, count, |steps| {
                let source = size_of_val(steps) as u64;
                let mut inputs = reserve(context, count, control + source)?;
                for step in steps {
                    context.check_cancel()?;
                    if step.reserved != 0 { return Err(ARGUMENT); }
                    inputs.push(RegionInstruction { operation: operation(step.operation)?, operand: get_region(context, step.operand)? });
                }
                let converted = size_of_val(inputs.as_slice()) as u64;
                let handles = std::iter::once(seed).chain(steps.iter().map(|step| step.operand));
                let (outer, covered) = context.region_batch_outer::<false>(handles, control + source + capacity_bytes(&inputs))?;
                bridge::region_chain(initial, &inputs, source + converted, outer - source - converted, covered, context.cancel()).map_err(kernel)
            })?;
            out.write(context.publish_work(Object::Region(value), control)?);
            Ok(())
        })
    }
}

/// 四个描述按次序精确分割字表。既约性、幅值及非零轴由对应原生入口核验。
fn parameters<'a>(records: &[Rational], mut words: &'a [u32]) -> Result<[RationalInputLimbs<'a>; 4]> {
    let mut values = [RationalInputLimbs { sign: IntegerSign::Zero, numerator: &[], denominator: &[] }; 4];
    for (value, record) in values.iter_mut().zip(records) {
        let sign = match record.sign {
            -1 => IntegerSign::Negative,
            0 => IntegerSign::Zero,
            1 => IntegerSign::Positive,
            _ => return Err(ARGUMENT),
        };
        let (numerator, rest) = words.split_at_checked(record.numerator_words as usize).ok_or(ARGUMENT)?;
        let (denominator, rest) = rest.split_at_checked(record.denominator_words as usize).ok_or(ARGUMENT)?;
        if denominator.is_empty() { return Err(ARGUMENT); }
        *value = RationalInputLimbs { sign, numerator, denominator };
        words = rest;
    }
    if !words.is_empty() { return Err(ARGUMENT); }
    Ok(values)
}

/// Safety：独占上下文、四个描述和完整平坦幅值表、可写互斥输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_transform(
    ctx: *mut Opaque, owner: Handle, orientation: u32, records: *const Rational,
    words: *const u32, count: u32, out: *mut Handle,
) -> Status {
    // Safety：原生变换读取已校验四个描述的真实幅值，仅在结果发布后写句柄。
    unsafe {
        work(ctx, |context| {
            let orientation = match orientation {
                0 => SimilarityOrientation::Preserving,
                1 => SimilarityOrientation::Reversing,
                _ => return Err(ARGUMENT),
            };
            observed_parameters(ctx, context, owner, records, words, count, out, |object, [a, b, x, y], outer, cancel| {
                let Object::Region(region) = object else { return Err(HANDLE); };
                let transform = RegionSimilarity::from_limbs([a, b], [x, y], orientation);
                bridge::transform(region, transform, outer, cancel).map(Object::Region).map_err(kernel)
            })
        })
    }
}

/// Safety：独占上下文、四个描述和完整平坦幅值表、可写互斥输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_project(
    ctx: *mut Opaque, owner: Handle, records: *const Rational, words: *const u32,
    count: u32, out: *mut Handle,
) -> Status {
    // Safety：帧借用限制在本次调用；结果自持完整帧和闭区间。
    unsafe {
        work(ctx, |context| {
            observed_parameters(ctx, context, owner, records, words, count, out, |object, [x, y, a, b], outer, cancel| {
                let frame = LineProjectionFrame::from_limbs([x, y], [a, b]);
                project_object(object, frame, outer, cancel).map(Object::Projection)
            })
        })
    }
}

/// @brief 投影代数区域、代数分维报告、余部或独立代数点线，保留高次端点。失败不改写输出。
/// @complexity N 个实际片与点需 O(N log(N+1)) 次比较，另计位长、消元和实际字表。
/// # Safety
/// 本 DLL 的存活上下文由创建线程独占。四条规范描述、完整幅值数组各在一个分配内，
/// 已初始化且只读。输出独占可写一个句柄。各区间对齐、互斥并与上下文和内部存储分离，
/// 前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_project_algebraic(
    ctx: *mut Opaque, owner: Handle, records: *const Rational, words: *const u32,
    count: u32, out: *mut Handle,
) -> Status {
    // Safety：只在同步调用内借用帧。先验跨度与开销，取得自持结果并注册后一次写出。
    unsafe {
        work(ctx, |context| {
            observed_parameters(ctx, context, owner, records, words, count, out, |object, [x, y, a, b], outer, cancel| {
                let frame = LineProjectionFrame::from_limbs([x, y], [a, b]);
                project_algebraic_object(object, frame, outer, cancel).map(Object::AlgebraicProjection)
            })
        })
    }
}

/// @brief 在同一条直线上精确换帧，允许反向。成功返回新的自持投影，失败不写回。
/// @complexity n 段需 O(n+1) 次精确运算，另计输入位长和结果字数。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。四个有理描述和完整幅值数组分别来自单一分配，
/// 已初始化且只读。输出可写一个句柄。上述各区间对齐、互斥并与上下文及内部存储
/// 分离，调用方维持这些前件到返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_reframe(
    ctx: *mut Opaque, owner: Handle, records: *const Rational, words: *const u32,
    count: u32, out: *mut Handle,
) -> Status {
    // Safety：独占上下文和参数的借用仅限本次调用。范围与成本先检查，注册成功才写回。
    unsafe {
        work(ctx, |context| {
            observed_parameters(ctx, context, owner, records, words, count, out, |object, [x, y, a, b], outer, cancel| {
                let frame = LineProjectionFrame::from_limbs([x, y], [a, b]);
                match object {
                    Object::Projection(source) => bridge::reframe_projection(source, frame, outer, cancel)
                        .map(Object::Projection),
                    Object::AlgebraicProjection(source) => bridge::algebraic_projection::reframe(source, frame, outer, cancel)
                        .map(Object::AlgebraicProjection),
                    _ => return Err(HANDLE),
                }.map_err(kernel)
            })
        })
    }
}

// 所有类型分派在安全 Rust 内完成。二维区域单独走原有入口，整份报告只借读。
fn project_algebraic_object(
    object: &Object, frame: LineProjectionFrame<'_>, outer: u64, cancel: cosmos_api::CancellationToken<'_>,
) -> Result<cosmos_api::AlgebraicProjection> {
    use cosmos_api::AlgebraicDistanceGeometry as Geometry;
    match object {
        Object::AlgebraicRegion(region) => bridge::algebraic_projection::project(region, frame, outer, cancel),
        // 紧凑值没有独立分配，原内联槽全部留在 outer，按值的副本由桥与内核控制覆盖。
        Object::AlgebraicPoint(v) => bridge::algebraic_projection::project_parts(Geometry::Point(*v), frame, outer, cancel),
        Object::AlgebraicSegment(v) => bridge::algebraic_projection::project_parts(Geometry::Segment(*v), frame, outer, cancel),
        Object::ErosionCurves(v) => bridge::algebraic_projection::project_parts(v.into(), frame, outer, cancel),
        Object::ErosionPoints(v) => bridge::algebraic_projection::project_parts(v.into(), frame, outer, cancel),
        Object::Parts(report) => {
            let source = match report {
                Parts::AlgebraicIntersection(v) => Geometry::OrdinaryIntersection(v),
                Parts::AlgebraicWireIntersection(v) => Geometry::WireIntersection(v),
                Parts::Inset(v) => Geometry::Inset(v),
                _ => return Err(HANDLE),
            };
            bridge::algebraic_projection::project_parts(source, frame, report_outer(report, outer)?, cancel)
        }
        _ => return Err(HANDLE),
    }.map_err(kernel)
}

fn project_object(
    object: &Object, frame: LineProjectionFrame<'_>, outer: u64, cancel: cosmos_api::CancellationToken<'_>,
) -> Result<cosmos_api::LineProjection> {
    use bridge::ProjectionPart as Part;
    let one = |part| bridge::project_part(part, frame, outer, cancel);
    match object {
        Object::Region(region) => bridge::project_region(region, frame, outer, cancel),
        Object::Wire(wire) => bridge::project_wire(wire, frame, outer, cancel),
        Object::Point(point) => one(Part::Point(*point)),
        Object::PointSet(points) => one(Part::PointSet(points)),
        Object::ContactCurves(curves) => one(Part::ContactCurves(curves)),
        Object::IsolatedPoints(points) => one(Part::IsolatedPoints(points)),
        Object::WireIsolatedPoints(points) => one(Part::WireIsolatedPoints(points)),
        Object::Parts(report) => {
            let outer = report_outer(report, outer)?;
            match report {
                Parts::RegionIntersection(value) => bridge::project_ordinary(value, frame, outer, cancel),
                Parts::WireIntersection(value) => bridge::project_wire_intersection(value, frame, outer, cancel),
                Parts::Inset(_) | Parts::AlgebraicIntersection(_) | Parts::AlgebraicWireIntersection(_) => return Err(HANDLE),
            }
        }
        _ => return Err(HANDLE),
    }.map_err(kernel)
}

/// observed_parameters 扣掉完整 Parts，原生入口只重计分项本体。补回未被覆盖的包裹与对齐。
fn report_outer(report: &Parts, outer: u64) -> Result<u64> {
    let inline = match report {
        Parts::RegionIntersection(v) =>
            size_of_val(v.area()) + size_of_val(v.contact_curves()) + size_of_val(v.isolated_points()),
        Parts::WireIntersection(v) => size_of_val(v.curves()) + size_of_val(v.isolated_points()),
        // SDK 对这三种报告在编译时核实成员内联总和与报告本体相等。
        Parts::Inset(v) => size_of_val(v),
        Parts::AlgebraicIntersection(v) => size_of_val(v),
        Parts::AlgebraicWireIntersection(v) => size_of_val(v),
    };
    let rest = size_of_val(report).checked_sub(inline).ok_or(crate::status::INTERNAL)?;
    outer.checked_add(rest as u64).ok_or(LIMIT)
}

#[cfg(test)]
#[path = "projection_tests.rs"]
mod projection_tests;

const PARAMETER_CONTROL: u64 = QUERY_CONTROL + (4 * size_of::<Rational>() + size_of::<Handle>()) as u64;

// 解析前仍持有原对象和完整外部字表。仅在调用已承担这两份借用的内核时移交。
fn parameter_budget(context: &Context, object: &Object, count: usize) -> Result<(u64, u64)> {
    let words = count.checked_mul(size_of::<u32>()).ok_or(LIMIT)? as u64;
    let live = PARAMETER_CONTROL.checked_add(words).ok_or(LIMIT)?;
    context.outer(0, live)?;
    let outer = context.outer(object.borrowed(None)?, PARAMETER_CONTROL)?;
    Ok((live, outer))
}

/// Safety：C 前件保证实际读写区间，函数在创建借用前验证各范围及互斥。
unsafe fn observed_parameters(
    ctx: *mut Opaque, context: &mut Context, owner: Handle, records: *const Rational,
    words: *const u32, count: u32, out: *mut Handle,
    execute: impl FnOnce(&Object, [RationalInputLimbs<'_>; 4], u64, cosmos_api::CancellationToken<'_>) -> Result<Object>,
) -> Result<()> {
    let count = count as usize;
    check_spans(ctx, &[span(records, 4)?, span(words, count)?, span(out, 1)?])?;
    context.has_room()?;
    let object = context.get(owner)?;
    let (live, outer) = parameter_budget(context, object, count)?;
    // Safety：字段描述与幅值表完整有效，与输出互斥。内核已自行计入全部幅值字。
    let value = unsafe {
        with_input(records, 4, |records| {
            with_input(words, count, |words| execute(object, parameters(records, words)?, outer, context.cancel()))
        })
    }?;
    // Safety：已校验的一份互斥句柄输出。成功发布之前不写。
    unsafe { out.write(context.publish_work(value, live)?) };
    Ok(())
}

/// Safety：独占上下文及可写互斥结果句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_measure(
    ctx: *mut Opaque, owner: Handle, width_bits: u32, out: *mut Handle,
) -> Status {
    // Safety：只提交有证冻结结果，内核失败保持输出。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let object = context.get(owner)?;
            context.has_room()?;
            let control = QUERY_CONTROL + size_of::<Handle>() as u64;
            let outer = context.outer(object.borrowed(None)?, control)?;
            let value = match object {
                Object::Region(region) => bridge::measure_region(region, width_bits, outer, context.cancel()).map(Object::RegionMeasure),
                Object::AlgebraicRegion(region) => bridge::measure_algebraic_region(
                    region, width_bits, outer, context.cancel(),
                ).map(Object::RegionMeasure),
                Object::Wire(wire) => bridge::measure_wire(wire, width_bits, outer, context.cancel()).map(Object::WireLength),
                Object::AlgebraicProjection(value) => bridge::algebraic_projection::measure(
                    value, width_bits, outer, context.cancel(),
                ).map(Object::WireLength),
                Object::Projection(value) => bridge::measure_projection(
                    value, width_bits, outer, context.cancel(),
                ).map(Object::WireLength),
                Object::ContactCurves(curves) => bridge::measure_contact_curves(
                    curves, width_bits, outer, context.cancel(),
                ).map(Object::WireLength),
                Object::ErosionCurves(curves) => bridge::measure_algebraic_curves(
                    curves, width_bits, outer, context.cancel(),
                ).map(Object::WireLength),
                _ => return Err(HANDLE),
            }.map_err(kernel)?;
            out.write(context.publish_work(value, control)?);
            Ok(())
        })
    }
}
