//! 一份投影的最窄正占用或最窄有界间隙。内联返回，不注册句柄。
use super::QUERY_CONTROL;
use crate::{
    abi::Handle, context::Context, ffi::{Opaque,advanced::output,work}, object::Object,
    status::{ARGUMENT,HANDLE,LIMIT,Result,Status,kernel},
};
use cosmos_api::{ProjectionMinimum,ProjectionWidthKind,bridge::projection_width};
use std::mem::size_of;

#[repr(C)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct Minimum {
    first_index: u64,
    tie_count: u64,
    order: i32,
    reserved: u32,
}

const _: () = assert!(size_of::<Minimum>() == 24);
const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Minimum;5], [Option<ProjectionMinimum>;4], [ProjectionWidthKind;4], [Handle;4], [u64;6],
)>() as u64;

fn compare(context: &Context, owner: Handle, kind: u32, limit: u64) -> Result<Minimum> {
    context.outer(0,CONTROL)?;
    let kind = match kind {
        0 => ProjectionWidthKind::Occupied,
        1 => ProjectionWidthKind::InternalGap,
        _ => return Err(ARGUMENT),
    };
    let image = context.get(owner)?;
    let run = || context.outer(image.borrowed(None)?,CONTROL);
    let value = match image {
        Object::Projection(p) => projection_width::ordinary(p,kind,limit,run()?,context.cancel()),
        Object::AlgebraicProjection(p) => projection_width::algebraic(p,kind,limit,run()?,context.cancel()),
        _ => return Err(HANDLE),
    }.map_err(kernel)?;
    let record = match value {
        Some(hit) => Minimum {
            first_index:u64::try_from(hit.first_index).map_err(|_|LIMIT)?,
            tie_count:u64::try_from(hit.tie_count).map_err(|_|LIMIT)?,
            order:hit.order as i32, reserved:0,
        },
        None => Minimum {first_index:0,tie_count:0,order:0,reserved:0},
    };
    context.check_cancel()?;
    Ok(record)
}

/// @brief 定位最小正占用或内部间隙，精确比较纳米限值。无适用值时返回全零记录。
/// @complexity N 行 O(N+1) 次精确操作，另计表达式和位长。失败不改输出。
/// # Safety
/// 本 DLL 的存活上下文由创建线程独占且不重入。非空 out 必须对齐并可独占写入
/// 一个结果，与上下文及内部存储分离。所有前件保持到本次同步调用返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_compare_minimum_width(
    ctx: *mut Opaque, owner: Handle, kind: u32, limit_nm: u64, out: *mut Minimum,
) -> Status {
    // Safety：work 同步独占有效上下文，先检查独立输出范围，最终取消判定通过后只写一次。
    unsafe { work(ctx,|context| {
        output(ctx,out)?;
        let value = compare(context,owner,kind,limit_nm)?;
        out.write(value);
        Ok(())
    }) }
}

#[cfg(test)]
#[test]
fn width_budget_failure_preserves_both_owners_and_the_output() {
    use crate::{ffi::test_context::Opened,status::{BUDGET,OK}};
    let mut ctx = Opened::new();
    let (plain,exact,resident) = ctx.with(|live| {
        let frame = cosmos_api::LineProjectionFrame::from_integers([0,0],[1,0]);
        let p = cosmos_api::Region::rectangle([0,0],[3,4]).unwrap().project_onto_line(frame).unwrap();
        let q = p.to_algebraic().unwrap();
        let a = live.publish_work(Object::Projection(p),0).unwrap();
        let b = live.publish_work(Object::AlgebraicProjection(q),0).unwrap();
        (a,b,live.outer(0,0).unwrap())
    });
    let sentinel = Minimum {first_index:13,tie_count:8,order:7,reserved:6};
    for (sufficient,expected) in [(true,OK),(false,BUDGET)] {
        let before = ctx.with(|live| {
            if !sufficient { live.leave_test_budget(CONTROL); }
            live.outer(0,0).unwrap()
        });
        if sufficient { assert_eq!(before,resident); }
        for h in [plain,exact] {
            let mut out = sentinel;
            // Safety：独占真实 open 上下文，本线程同步调用，单个栈上输出独立且可写。
            let status = unsafe { cosmos_v1_projection_compare_minimum_width(ctx.raw(),h,0,3,&mut out) };
            assert_eq!(status,expected);
            if sufficient {
                assert_eq!(out,Minimum {first_index:0,tie_count:1,order:0,reserved:0});
            } else {
                assert_eq!(out,sentinel);
            }
            ctx.with(|live| {
                assert!(live.get(h).is_ok());
                assert_eq!(live.outer(0,0).unwrap(),before);
            });
        }
    }
    ctx.with(|live| {
        live.release(plain).unwrap();
        live.release(exact).unwrap();
    });
}
