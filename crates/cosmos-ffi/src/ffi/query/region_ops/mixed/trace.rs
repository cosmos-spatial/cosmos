//! 混合布尔链成品报告的构造、只读访问与区域移交。
use super::{Handle, Object, Opaque, QUERY_CONTROL, Status, Step, check_spans, span, submit};
use crate::{
    allocations::Registration,
    ffi::call,
    views::mixed_chain::{Source, Span, record, source},
};
use std::mem::size_of;

const READ: u64 = QUERY_CONTROL + size_of::<(
    [cosmos_api::RegionChainSpan<'_>; 4], [Span; 3], [Source; 4], [usize; 32],
)>() as u64;
const TAKE: u64 = QUERY_CONTROL + size_of::<(
    [Object; 4], [Registration; 3], [cosmos_api::MixedRegionChainTrace; 3], [usize; 32], Handle,
)>() as u64;

/// @brief 原序执行精确正则布尔，将成品区域、共段来源和两侧赋值作为同一报告交付。
/// @post 空链也追溯种子，空成品没有子片。取消、超限或失败保留输入与原输出。
/// @complexity 除混合链成本外，按各周期对数定位、实际成品经过、来源及排序计。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。非空 steps 为单一分配中 count 个完整初始化的
/// 只读行，空表可传空指针。out 独占可写一个句柄。各区间须对齐、互斥且与
/// 上下文及其存储分离，调用方保证全部前件直至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_mixed_region_chain(
    ctx: *mut Opaque, seed: Handle, steps: *const Step, count: u32, out: *mut Handle,
) -> Status {
    // Safety：与普通交付相同的受检借用和独占输出，只切换为追溯结果。
    unsafe { submit::<true>(ctx, seed, steps, count, out) }
}

/// 读成品子片和两侧赋值，标量借用至报告移交或释放。预取消仍可读。
/// 常数次目录定位及实际精确解码，失败不写回。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。out 对齐且独占可写一行，与上下文及其
/// 内部存储分离，前件维持至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_mixed_chain_span(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, out: *mut Span,
) -> Status {
    // Safety：先检查互斥输出和工作集，取得完整记录后才写回。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<Span>() as u64)?;
        out.write(record(context.get(owner)?, owner, piece, index)?);
        Ok(())
    }) }
}

/// 按报告内位置读取一项共段来源。逐级检查下标，失败时保留原输出。
/// 常数次目录定位及实际精确解码，预取消仍可读。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。out 独占可写一行且对齐，与上下文及其
/// 内部存储分离，所有前件维持至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_mixed_chain_source(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, position: u64, out: *mut Source,
) -> Status {
    // Safety：调用方保证唯一有效输出。位置和归属检查成功后才写回。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<Source>() as u64)?;
        out.write(source(context.get(owner)?, piece, index, position)?);
        Ok(())
    }) }
}

/// 移交同一代数区域，成功后原报告及其标量失效。失败保持报告，预取消仍可移交。
/// 固定数量登记检查及已有桶的探测，不重建几何。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。out 独占可写一个句柄且对齐，与上下文及
/// 内部存储分离，前件保持至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_take_mixed_region(
    ctx: *mut Opaque, owner: Handle, out: *mut Handle,
) -> Status {
    // Safety：只向已核的互斥输出写入登记移交成功的句柄。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        out.write(context.take_traced_region(owner, TAKE, crate::context::TraceKind::MixedChain)?);
        Ok(())
    }) }
}
