//! 场景的 C 输入与精确见证移交。报告只存业务标识和自持结果。
mod records;
mod read;
#[cfg(test)]
mod tests;

use super::{QUERY_CONTROL, capacity_bytes, check_spans, reserve};
use crate::{
    abi::{Handle, MAX_POINTS}, context::Context,
    ffi::{Opaque, advanced::output, span, with_input, work},
    object::Object, status::{ARGUMENT, HANDLE, INTERNAL, LIMIT, RANGE, Result, Status, kernel},
};
use cosmos_api::{SceneObject, SceneReport, SceneRule, bridge::scene};
use records::{Item, Rule};
use std::mem::{size_of, size_of_val};

const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Item; 4], [Rule; 5], [SceneObject<'static>; 5], [SceneRule; 6],
    [Vec<SceneObject<'static>>; 4], [Vec<SceneRule>; 4], [Result<Object>; 4],
    [cosmos_api::ScenePair<'static>; 4], [Handle; 5], [usize; 48], [u64; 12],
)>() as u64;

fn report(object: &Object) -> Result<&SceneReport> {
    if let Object::Scene(value) = object { Ok(value) } else { Err(HANDLE) }
}

/// @brief 只转移转换表的活动前缀与已登记的不同区域，余量和原 C 表继续计费。
/// @complexity 转换和核对 O(N+Q)。两表按实获容量先后准入，共享几何按物理并集借用。
fn build(context: &Context, raw: &[Item], tests: &[Rule], radius: u64, live: u64) -> Result<Object> {
    let mut items = reserve(context, raw.len(), live)?;
    let with_items = live.checked_add(capacity_bytes(&items)).ok_or(LIMIT)?;
    let mut rules = reserve(context, tests.len(), with_items)?;
    for item in raw {
        context.check_cancel()?;
        items.push(SceneObject { id: item.id, material: context.get(item.material)?.region_ref()? });
    }
    for &rule in tests {
        context.check_cancel()?;
        rules.push(rule.decode()?);
    }
    let (resident, covered) = context.region_batch_outer::<true>(raw.iter().map(|item| item.material),
        with_items.checked_add(capacity_bytes(&rules)).ok_or(LIMIT)?)?;
    let outer = resident.checked_sub(covered)
        .and_then(|n| n.checked_sub(size_of_val(items.as_slice()) as u64))
        .and_then(|n| n.checked_sub(size_of_val(rules.as_slice()) as u64)).ok_or(INTERNAL)?;
    scene::query(&items, &rules, radius, outer, context.cancel()).map(Object::Scene).map_err(kernel)
}

/// @brief 一次建立普通与代数闭材料的静态邻域和多条件报告。失败保留输入和输出。
/// @pre 编号按本次输入，业务标识同批唯一。空表可传空指针。所有量均为整纳米。
/// @complexity 按两轴闭盒对、指定对、真实排列与被比较的条件计费。密集可达二次。
/// # Safety
/// 本 DLL 创建线程独占活上下文。两输入各在一份有效分配内完整初始化、只读。
/// out 独占可写一个句柄，所有区间对齐、互斥并与上下文及其存储分离至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_query_scene(
    ctx: *mut Opaque, objects: *const Item, count: u32, rules: *const Rule, rule_count: u32,
    radius_nm: u64, out: *mut Handle,
) -> Status {
    // Safety：先验两个连续区间，借用在登记前结束，成功后仅写一次。
    unsafe { work(ctx, |context| {
        let (n, q) = (count as usize, rule_count as usize);
        if n > MAX_POINTS || q > MAX_POINTS { return Err(LIMIT); }
        check_spans(ctx, &[span(objects, n)?, span(rules, q)?, span(out, 1)?])?;
        context.has_room()?;
        let raw_bytes = n.checked_mul(size_of::<Item>())
            .and_then(|a| a.checked_add(q.checked_mul(size_of::<Rule>())?)).ok_or(LIMIT)?;
        let live = CONTROL.checked_add(raw_bytes as u64).ok_or(LIMIT)?;
        context.outer(0, live)?;
        let value = with_input(objects, n, |items| with_input(rules, q, |tests| {
            build(context, items, tests, radius_nm, live)
        }))?;
        out.write(context.publish_work(value, live)?);
        Ok(())
    }) }
}

/// @brief 拷贝一组真实点对，按升序对象号排列。未记录相应量测时成功写零。
/// @complexity O(W) 时间及空间，仅复制所选见证。报告保持可读。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。out 对齐且独占可写一个句柄，
/// 与上下文和内部存储分离，前件维持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scene_witness(
    ctx: *mut Opaque, owner: Handle, index: u32, boundary: u32, out: *mut Handle,
) -> Status {
    // Safety：检查输出、类型和下标。先完成新登记或确认无见证，最后写回。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        if boundary > 1 { return Err(ARGUMENT); }
        let object = context.get(owner)?;
        let source = report(object)?;
        let i = index as usize;
        let pair = source.pair(i).ok_or(RANGE)?;
        let present = if boundary == 0 { pair.distance_order.is_some() } else { pair.has_boundary_witness };
        let result = if present {
            context.has_room()?;
            let outer = context.outer(object.borrowed(None)?, CONTROL)?;
            let value = scene::witness(source, i, boundary == 1, outer, context.cancel())
                .map_err(kernel)?.ok_or(INTERNAL)?;
            context.publish_work(Object::Distance(value), CONTROL)?
        } else {
            context.check_cancel()?;
            0
        };
        out.write(result);
        Ok(())
    }) }
}
