use super::{Opaque, advanced::{TABLE_CONTROL, output, write_rows}, call};
use crate::{
    abi::Handle,
    object::Object,
    status::{HANDLE, INTERNAL, RANGE, Status},
};
use cosmos_api::RegionComponentKind;

#[repr(C)]
pub(crate) struct WalkInfo {
    left: u64,
    edges: u64,
}

#[repr(C)]
pub(crate) struct ComponentInfo {
    members: u64,
    kind: u32,
    reserved: u32,
}

/// Safety：独占有效上下文和一个互斥可写的游走概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_walk_info(ctx: *mut Opaque, owner: Handle, index: u64, out: *mut WalkInfo) -> Status {
    // Safety：有效输出与已发布几何分离，固定计量准入后才写出。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, TABLE_CONTROL + size_of::<WalkInfo>() as u64)?;
        let Object::Region(region) = context.get(owner)? else { return Err(HANDLE); };
        let walk = region.walk(index as usize).ok_or(RANGE)?;
        out.write(WalkInfo { left: walk.left_component as u64, edges: walk.edge_count() as u64 });
        Ok(())
    }) }
}

/// Safety：独占有效上下文和 count 个互斥可写的边号。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_walk_edges(
    ctx: *mut Opaque, owner: Handle, index: u64, first: u64, count: u32, out: *mut u64,
) -> Status {
    // Safety：从真游走 O(1) 读取每个原顺序边号；全批暂存成功后才写。
    unsafe { call(ctx, |context| {
        let Object::Region(region) = context.get(owner)? else { return Err(HANDLE); };
        let walk = region.walk(index as usize).ok_or(RANGE)?;
        write_rows(ctx, context, first, count, walk.edge_count(), out, |i| {
            walk.edge(i).map(|edge| edge as u64).ok_or(INTERNAL)
        })
    }) }
}

/// Safety：独占有效上下文和一个互斥可写的分量概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_component_info(
    ctx: *mut Opaque, owner: Handle, index: u64, out: *mut ComponentInfo,
) -> Status {
    // Safety：按冻结分量号读种类与长度，固定计量准入后写。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, TABLE_CONTROL + size_of::<ComponentInfo>() as u64)?;
        let Object::Region(region) = context.get(owner)? else { return Err(HANDLE); };
        let component = region.component(index as usize).ok_or(RANGE)?;
        let kind = match component.kind {
            RegionComponentKind::Exterior => 0,
            RegionComponentKind::Interior => 1,
            RegionComponentKind::Hole => 2,
        };
        out.write(ComponentInfo { members: component.member_count() as u64, kind, reserved: 0 });
        Ok(())
    }) }
}

/// Safety：独占有效上下文和 count 个互斥可写的成员号。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_component_members(
    ctx: *mut Opaque, owner: Handle, index: u64, first: u64, count: u32, out: *mut u64,
) -> Status {
    // Safety：从真分量 O(1) 读取每个原顺序成员；全批暂存成功后才写。
    unsafe { call(ctx, |context| {
        let Object::Region(region) = context.get(owner)? else { return Err(HANDLE); };
        let component = region.component(index as usize).ok_or(RANGE)?;
        write_rows(ctx, context, first, count, component.member_count(), out, |i| {
            component.member(i).map(|member| member as u64).ok_or(INTERNAL)
        })
    }) }
}
