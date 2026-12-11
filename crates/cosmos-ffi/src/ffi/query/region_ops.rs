use super::{QUERY_CONTROL, capacity_bytes, check_spans, reserve};
use crate::{
    abi::{Handle, MAX_POINTS, Rational},
    context::Context,
    ffi::{Opaque, work, span, with_input},
    object::Object,
    status::{ARGUMENT, HANDLE, LIMIT, Result, Status, kernel},
};
use cosmos_api::{IntegerSign, LineProjectionFrame, Region, RegionInstruction, RegionSimilarity,
    SimilarityOrientation, bridge::{self, MaterialBooleanOperation as Operation, RationalInputLimbs}};
use std::mem::{size_of, size_of_val};

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Step {
    operand: Handle,
    operation: u32,
    reserved: u32,
}

fn operation(value: u32) -> Result<Operation> {
    match value {
        0 => Ok(Operation::Union),
        1 => Ok(Operation::Intersection),
        2 => Ok(Operation::Difference),
        3 => Ok(Operation::SymmetricDifference),
        _ => Err(ARGUMENT),
    }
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
                let (outer, covered) = context.region_batch_outer(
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
                let (outer, covered) = context.region_batch_outer(handles, control + source + capacity_bytes(&inputs))?;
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
                let value = match object {
                    Object::Region(region) => bridge::project_region(region, frame, outer, cancel),
                    Object::Wire(wire) => bridge::project_wire(wire, frame, outer, cancel),
                    _ => return Err(HANDLE),
                };
                value.map(Object::Projection).map_err(kernel)
            })
        })
    }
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
    let control = QUERY_CONTROL + (4 * size_of::<Rational>() + size_of::<Handle>()) as u64;
    let outer = context.outer(object.borrowed(None)?, control)?;
    // Safety：字段描述与幅值表完整有效，与输出互斥。内核已自行计入全部幅值字。
    let value = unsafe {
        with_input(records, 4, |records| {
            with_input(words, count, |words| execute(object, parameters(records, words)?, outer, context.cancel()))
        })
    }?;
    let live = control + (count * size_of::<u32>()) as u64;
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
                Object::Wire(wire) => bridge::measure_wire(wire, width_bits, outer, context.cancel()).map(Object::WireLength),
                _ => return Err(HANDLE),
            }.map_err(kernel)?;
            out.write(context.publish_work(value, control)?);
            Ok(())
        })
    }
}
