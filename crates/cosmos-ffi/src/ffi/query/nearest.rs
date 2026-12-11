use super::{QUERY_CONTROL, capacity_bytes, check_spans, points};
use crate::{
    abi::{Handle, MAX_POINTS, Point},
    ffi::{Opaque, call, work, span, with_input},
    object::Object,
    query::{NEAREST_ARC, NEAREST_DISTANCE, NEAREST_POINT},
    status::{ARGUMENT, HANDLE, LIMIT, RANGE, Status, kernel},
    views::Scalar,
};
use cosmos_api::{NearestArc, bridge};
use std::mem::{size_of, size_of_val};

/// Safety：独占上下文及一个可写、互斥的查询行数。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_nearest_count(ctx: *mut Opaque, owner: Handle, out: *mut u64) -> Status {
    // Safety：只在对应结果及输出通过检查后写入固定长度值。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, QUERY_CONTROL + size_of::<u64>() as u64)?;
        let Object::Nearest(report) = context.get(owner)? else { return Err(HANDLE); };
        out.write(report.query_count() as u64);
        Ok(())
    }) }
}

/// Safety：有效独占上下文、点输入数组和一个互斥可写句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_nearest(
    ctx: *mut Opaque, owner: Handle, input: *const Point, count: u32, target: u32, out: *mut Handle,
) -> Status {
    // Safety：先验证控件与借用，最后发布按原查询次序自持的批结果。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let boundary = match target { 0 => false, 1 => true, _ => return Err(ARGUMENT) };
            check_spans(ctx, &[span(input, count)?, span(out, 1)?])?;
            context.has_room()?;
            let object = context.get(owner)?;
            let Object::Region(region) = object else { return Err(HANDLE); };
            let live = QUERY_CONTROL + size_of::<Handle>() as u64 + (count * size_of::<Point>()) as u64;
            let value = with_input(input, count, |input| {
                let points = points(context, input, live)?;
                let tail = capacity_bytes(&points) - size_of_val(points.as_slice()) as u64;
                let outer = context.outer(object.borrowed(None)?, live + tail)?;
                bridge::nearest(region, &points, boundary, outer, context.cancel()).map_err(kernel)
            })?;
            let result = bridge::index_nearest(value, context.outer(0, live)?, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::Nearest(result), live)?);
            Ok(())
        })
    }
}

#[repr(C)]
pub(crate) struct Row {
    query: Point,
    has_material: u32,
    reserved: u32,
    squared_distance: Scalar,
    points: u64,
    arcs: u64,
}

/// Safety：独占上下文及一条可写的已发布最近见证概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_nearest_row(
    ctx: *mut Opaque, owner: Handle, row: u64, out: *mut Row,
) -> Status {
    // Safety：冻结行及范围核验后一次写完整概要。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, QUERY_CONTROL + size_of::<Row>() as u64)?;
            let Object::Nearest(result) = context.get(owner)? else { return Err(HANDLE); };
            let record = result.get(row as usize).ok_or(RANGE)?;
            let [x, y] = record.query;
            let mut answer = Row { query: Point { x, y }, has_material: 0, reserved: 0,
                squared_distance: Scalar::default(), points: 0, arcs: 0 };
            if let Some(record) = record.nearest {
                answer.has_material = 1;
                answer.squared_distance = Scalar { owner, row, table: NEAREST_DISTANCE, field: 0 };
                answer.points = record.point_count() as u64;
                answer.arcs = record.arc_count() as u64;
            }
            out.write(answer);
            Ok(())
        })
    }
}

/// Safety：独占上下文及两个对齐可写精确标量定位符。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_nearest_point(
    ctx: *mut Opaque, owner: Handle, row: u64, witness: u32, out: *mut [Scalar; 2],
) -> Status {
    // Safety：行及见证位置核验后才写出坐标定位符。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, QUERY_CONTROL + size_of::<[Scalar; 2]>() as u64)?;
            let Object::Nearest(result) = context.get(owner)? else { return Err(HANDLE); };
            result.point(row as usize, witness as usize).map_err(kernel)?;
            let first = witness.checked_mul(2).ok_or(LIMIT)?;
            out.write([first, first + 1].map(|field| Scalar { owner, row, table: NEAREST_POINT, field }));
            Ok(())
        })
    }
}

#[repr(C)]
pub(crate) struct Arc {
    endpoints: [Scalar; 4],
    full_circle: u32,
    reserved: u32,
}

/// Safety：独占上下文及一条可写圆弧。圆心与平方半径由同行查询点及平方距取得。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_nearest_arc(
    ctx: *mut Opaque, owner: Handle, row: u64, witness: u32, out: *mut Arc,
) -> Status {
    // Safety：整圆无需端点。非整圆闭弧的端点定位符复用同一冻结见证。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, QUERY_CONTROL + size_of::<Arc>() as u64)?;
            let Object::Nearest(result) = context.get(owner)? else { return Err(HANDLE); };
            let full_circle = matches!(result.arc(row as usize, witness as usize).map_err(kernel)?, NearestArc::Circle);
            let endpoints = if full_circle {
                [Scalar::default(); 4]
            } else {
                let first = witness.checked_mul(4).ok_or(LIMIT)?;
                [first, first + 1, first + 2, first + 3].map(|field| Scalar { owner, row, table: NEAREST_ARC, field })
            };
            out.write(Arc { endpoints, full_circle: u32::from(full_circle), reserved: 0 });
            Ok(())
        })
    }
}
