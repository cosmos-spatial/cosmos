//! C 有序加工链。原指令行借用到同步返回，逻辑次序与物理去重相互独立。
use super::{QUERY_CONTROL, Step, check_spans, material, mixed_outer, operation, reserve};
use crate::{
    abi::{Handle, MAX_POINTS},
    context::Context,
    ffi::{Opaque, span, with_input, work},
    object::Object,
    status::{ARGUMENT, LIMIT, Result, Status, kernel},
};
use cosmos_api::{MixedRegionInstruction, RegionRef, bridge};
use std::mem::size_of;

mod trace;
#[cfg(test)]
mod tests;

const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Handle; 5], [Step; 3], [RegionRef<'static>; 4], [MixedRegionInstruction<'static>; 3],
    [Vec<MixedRegionInstruction<'static>>; 3], [Result<Object>; 3], [usize; 24],
)>() as u64;

/// 每个位置保留一个逻辑操作，连同位置零的种子一起核对实际驻留。
/// 仅移交借用区域的物理并集和有效指令前缀。原始 C 行与容量余量仍在外层，
/// 取消状态由桥接入口单独移交。转换表在返回并尝试发布之前销毁。
fn build<'a, const TRACE: bool>(
    context: &'a Context, seed: Handle, initial: RegionRef<'a>, steps: &[Step],
    mut rows: Vec<MixedRegionInstruction<'a>>, live: u64,
) -> Result<Object> {
    for step in steps {
        context.check_cancel()?;
        if step.reserved != 0 { return Err(ARGUMENT); }
        let operation = operation(step.operation)?;
        let operand = material(context, step.operand)?;
        rows.push(MixedRegionInstruction { operation, operand });
    }
    let handles = std::iter::once(seed).chain(steps.iter().map(|step| step.operand));
    let outer = mixed_outer(context, handles, &rows, live)?;
    if TRACE {
        bridge::trace_mixed_region_chain(initial, &rows, outer, context.cancel())
            .map(Object::MixedChainTrace).map_err(kernel)
    } else {
        bridge::mixed_region_chain(initial, &rows, outer, context.cancel())
            .map(Object::AlgebraicRegion).map_err(kernel)
    }
}

/// @brief 按加工顺序对普通或代数种子及每步右侧执行精确二维正则布尔。
/// @post 纯接触不成面，空链保留种子几何。成功只写一个独立的代数区域句柄。
/// 错误、取消或超出容量均保留输入和原输出。保留位须为零。
/// @complexity 转接时间和空间随指令数线性增长。内核另计实际排列、锚点经过、
/// 精确位长和发布成本，经过涉及的每个逻辑位置按指令数对数更新。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。非空 steps 取自单一分配，含 count 个
/// 已初始化只读指令，空表可传空指针。out 独占可写一个句柄。各区间对齐且
/// 相互分离，不与上下文及其内部存储重叠，调用方维持这些条件至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_mixed_region_chain(
    ctx: *mut Opaque, seed: Handle, steps: *const Step, count: u32, out: *mut Handle,
) -> Status {
    // Safety：完整转交本入口要求的上下文、指令和输出前件，选择直接交付区域。
    unsafe { submit::<false>(ctx, seed, steps, count, out) }
}

/// 共用同一次指令核验和物理转交。追溯模式还计入真实来源、切点和目录的内核费用。
/// # Safety
/// 创建线程独占存活上下文。非空 steps 含单一分配的 count 项完整只读记录，
/// out 独占可写一个句柄。各区间对齐、互斥、与上下文及内部存储分离至返回。
unsafe fn submit<const TRACE: bool>(
    ctx: *mut Opaque, seed: Handle, steps: *const Step, count: u32, out: *mut Handle,
) -> Status {
    // Safety：调用方提供上述独占上下文及完整区间。先检查范围并准入，再借用
    // 指令表。本次借用结束且结果登记成功后，才向互斥输出写回一个句柄。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            check_spans(ctx, &[span(steps, count)?, span(out, 1)?])?;
            context.has_room()?;
            let initial = material(context, seed)?;
            let bytes = count.checked_mul(size_of::<Step>()).ok_or(LIMIT)? as u64;
            let live = CONTROL.checked_add(bytes).ok_or(LIMIT)?;
            let rows = reserve(context, count, live)?;
            let value = with_input(steps, count, |steps| build::<TRACE>(context, seed, initial, steps, rows, live))?;
            out.write(context.publish_work(value, live)?);
            Ok(())
        })
    }
}
