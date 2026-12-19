//! 场景读取只使用已签发的报告。无二次几何运算，预取消时仍可读。
use super::{CONTROL, Context, Handle, Opaque, RANGE, Result, SceneReport, Status, output, report};
use super::records::{Info, ObjectInfo, Pair, Rule};
use crate::ffi::call;
use std::mem::size_of;

const READ: u64 = CONTROL + size_of::<([Pair; 4], [Rule; 4], [ObjectInfo; 4], [Info; 4], [u32; 12])>() as u64;

fn source<T>(ctx: *mut Opaque, context: &Context, owner: Handle, out: *mut T) -> Result<&SceneReport> {
    output(ctx, out)?;
    context.outer(0, READ + size_of::<T>() as u64)?;
    report(context.get(owner)?)
}

/// O(1) 读取同一报告的数量、闭阈值和闭盒候选数。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_info(ctx: *mut Opaque, owner: Handle, out: *mut Info) -> Status {
    // Safety：验证报告与单项输出后一次写入。
    unsafe { call(ctx, |context| {
        let result = Info::new(source(ctx, context, owner, out)?);
        out.write(result);
        Ok(())
    }) }
}

/// O(1) 按原号读对象，即使没有任何关联行也保留业务标识。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_object(
    ctx: *mut Opaque, owner: Handle, object: u32, out: *mut ObjectInfo,
) -> Status {
    // Safety：报告和输出不相交，先核对象号再写回。
    unsafe { call(ctx, |context| {
        let scene = source(ctx, context, owner, out)?;
        let id = scene.object_id(object as usize).ok_or(RANGE)?;
        let rows = scene.incident(object as usize).ok_or(RANGE)?;
        out.write(ObjectInfo { id, incident_count: rows.len() as u32, reserved: 0 });
        Ok(())
    }) }
}

/// O(1) 按对象和关联序号查关系行号。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_incident(
    ctx: *mut Opaque, owner: Handle, object: u32, position: u32, out: *mut u32,
) -> Status {
    // Safety：完成两级下标和输出检查后写回一个行号。
    unsafe { call(ctx, |context| {
        let rows = source(ctx, context, owner, out)?.incident(object as usize).ok_or(RANGE)?;
        out.write(*rows.get(position as usize).ok_or(RANGE)?);
        Ok(())
    }) }
}

/// O(1) 从原号恢复规则方向、类型和下限。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_rule(
    ctx: *mut Opaque, owner: Handle, index: u32, out: *mut Rule,
) -> Status {
    // Safety：先核对输出和规则号，成功后写完整规则。
    unsafe { call(ctx, |context| {
        let rule = source(ctx, context, owner, out)?.rule(index as usize).ok_or(RANGE)?;
        out.write(Rule::from_rule(rule));
        Ok(())
    }) }
}

/// O(1) 按关系行号读两侧标识、九格、闭邻域和冲突数量。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_pair(
    ctx: *mut Opaque, owner: Handle, index: u32, out: *mut Pair,
) -> Status {
    // Safety：仅在报告、下标、输出全部通过后写一行。
    unsafe { call(ctx, |context| {
        let pair = source(ctx, context, owner, out)?.pair(index as usize).ok_or(RANGE)?;
        out.write(Pair::new(pair));
        Ok(())
    }) }
}

/// O(1) 按关系行与冲突序号恢复原规则号，不按相同规则去重。
/// # Safety
/// 创建线程独占本 DLL 活上下文。out 独占、对齐、可写，与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_conflict(
    ctx: *mut Opaque, owner: Handle, index: u32, position: u32, out: *mut u32,
) -> Status {
    // Safety：完成两级下标和输出检查后写回一个规则号。
    unsafe { call(ctx, |context| {
        let pair = source(ctx, context, owner, out)?.pair(index as usize).ok_or(RANGE)?;
        out.write(*pair.conflicts.get(position as usize).ok_or(RANGE)?);
        Ok(())
    }) }
}
