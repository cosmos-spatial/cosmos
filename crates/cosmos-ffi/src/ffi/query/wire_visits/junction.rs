//! 原轮廓开闭及有向接点的按值读取。编号只属于当前经过报告。
use super::{ABSENT, Handle, Opaque, RANGE, Status, call, position, read, read_with_extra, size_of};
use cosmos_api::{ContourClosure, WireSource, WireSourceJunction, WireSourceTransition, WireSourceVisit};

#[repr(C)]
pub(crate) struct Contour {
    first_source: u64, source_count: u64, first_visit: u64, visit_count: u64,
    closure: u32, reserved: u32,
}

#[repr(C)]
pub(crate) struct Junction {
    incoming: u64, outgoing: u64, transition: u32, reserved: u32,
}

// 读取一个接点时当前行与相邻行可以同时存活，原边命中列仅借读。
const EXTRA: u64 = size_of::<(
    [Option<WireSourceVisit<'static>>; 4], [Option<WireSourceJunction<'static>>; 3],
    [Option<WireSource>; 2], [Junction; 2], [Contour; 2], [usize; 24],
)>() as u64;

fn code(transition: WireSourceTransition) -> u32 {
    use WireSourceTransition::*;
    match transition {
        Start => 0,
        End => 1,
        Continue => 2,
        Enter => 3,
        Exit => 4,
        BeginBoundary => 5,
        FollowBoundary => 6,
        EndBoundary => 7,
        InteriorContact => 8,
        InteriorChange => 9,
        ComplementContact => 10,
        ComplementChange => 11,
    }
}

/// Safety：创建线程独占有效上下文。输出对齐，可写一个计数，与上下文、内部对象及其他访问分离。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_contour_count(
    ctx: *mut Opaque, owner: Handle, out: *mut u64,
) -> Status {
    // Safety：核对跨度、句柄和读取控制费用后一次写回。
    unsafe {
        call(ctx, |context| {
            let r = read(ctx, context, owner, out)?;
            out.write(r.contour_count() as u64);
            Ok(())
        })
    }
}

/// Safety：创建线程独占有效上下文，输出对齐且可写一个轮廓，与其他访问及内部对象互斥。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_contour(
    ctx: *mut Opaque, owner: Handle, contour: u64, out: *mut Contour,
) -> Status {
    // Safety：两个范围来自同一份自持轮廓目录，全部定位成功后提交。
    unsafe {
        call(ctx, |context| {
            let r = read_with_extra(ctx, context, owner, out, EXTRA)?;
            let i = position(contour)?;
            let (ids, closure) = r.contour(i).ok_or(RANGE)?;
            let rows = r.contour_range(i).ok_or(RANGE)?;
            out.write(Contour {
                first_source: ids.start as u64, source_count: ids.len() as u64,
                first_visit: rows.start as u64, visit_count: rows.len() as u64,
                closure: match closure { ContourClosure::Open => 0, ContourClosure::Closed => 1 },
                reserved: 0,
            });
            Ok(())
        })
    }
}

/// @brief 在原轮廓内找接点的实际入行与出行，位置及原边用相同经过和端号回读。
/// @post 越界返回 RANGE，失败保留输出。开放端缺行用 ABSENT。
/// @complexity 轮廓与声明表各对数时间，常数空间。
/// # Safety
/// 创建线程独占有效上下文，输出对齐可写一个接点，与上下文、内部对象及其他访问分离。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_junction(
    ctx: *mut Opaque, owner: Handle, i: u64, end: u32, out: *mut Junction,
) -> Status {
    // Safety：相邻经过的借用不越过调用，只传出编号和类别。
    unsafe {
        call(ctx, |context| {
            let r = read_with_extra(ctx, context, owner, out, EXTRA)?;
            let row = position(i)?;
            let j = match end {
                0 => r.junction_before(row),
                1 => r.junction_after(row),
                _ => return Err(RANGE),
            }.ok_or(RANGE)?;
            out.write(Junction {
                incoming: j.incoming.map_or(ABSENT, |n| n as u64),
                outgoing: j.outgoing.map_or(ABSENT, |n| n as u64),
                transition: code(j.kind), reserved: 0,
            });
            Ok(())
        })
    }
}
