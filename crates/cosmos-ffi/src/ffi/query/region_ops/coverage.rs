//! C 按区域出现次数选面。几何去重只影响计量，不能改变各位置的覆盖贡献。
use super::{QUERY_CONTROL, check_spans, material, mixed_outer, reserve};
use crate::{
    abi::{Handle, MAX_POINTS},
    allocations::Registration,
    context::{Context, TraceKind},
    ffi::{Opaque, call, span, with_input, work},
    object::Object,
    status::{ARGUMENT, LIMIT, Result, Status, kernel},
    views::coverage::{Source, Span, record, source},
};
use cosmos_api::{RegionCoverage, RegionRef, bridge};
use std::mem::size_of;

#[cfg(test)]
mod tests;

const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Handle; 5], [RegionCoverage; 4], [RegionRef<'static>; 4],
    [Vec<RegionRef<'static>>; 3], [Result<Object>; 3], [usize; 24],
)>() as u64;
const READ: u64 = QUERY_CONTROL + size_of::<(
    [cosmos_api::RegionCoverageSpan<'_>; 4], [Span; 3], [Source; 4], [usize; 32],
)>() as u64;
const TAKE: u64 = QUERY_CONTROL + size_of::<(
    [Object; 4], [Registration; 3], [cosmos_api::RegionCoverageTrace; 3], [usize; 32], Handle,
)>() as u64;

/// 零层会选中无界面。奇数规则不带阈值，必须显式填零。
fn rule(code: u32, threshold: u32) -> Result<RegionCoverage> {
    match (code, threshold) {
        (0, 1..) => Ok(RegionCoverage::AtLeast(threshold as usize)),
        (1, 1..) => Ok(RegionCoverage::Exactly(threshold as usize)),
        (2, 0) => Ok(RegionCoverage::Odd),
        _ => Err(ARGUMENT),
    }
}

/// 即使阈值超过项数，仍逐位置核实所有操作数。按下层有效借用一次移交，
/// 保留原数组及转换表余量。返回时转换表已释放，区域或报告自持。
fn build<'a, const TRACE: bool>(
    context: &'a Context, handles: &[Handle], rule: RegionCoverage, mut rows: Vec<RegionRef<'a>>, live: u64,
) -> Result<Object> {
    for &h in handles {
        context.check_cancel()?;
        rows.push(material(context, h)?);
    }
    let outer = mixed_outer(context, handles.iter().copied(), &rows, live)?;
    if TRACE {
        bridge::trace_region_coverage(&rows, rule, outer, context.cancel())
            .map(Object::CoverageTrace).map_err(kernel)
    } else {
        bridge::region_coverage(&rows, rule, outer, context.cancel())
            .map(Object::AlgebraicRegion).map_err(kernel)
    }
}

/// # Safety
/// 创建线程独占本 DLL 的活上下文。非空输入在单一分配内且完整初始化、同期只读，
/// out 独占可写一个句柄。区间对齐、互斥且与上下文及内部存储分离至同步返回。
unsafe fn submit<const TRACE: bool>(
    ctx: *mut Opaque, regions: *const Handle, count: u32, code: u32, threshold: u32, out: *mut Handle,
) -> Status {
    // Safety：调用方保证输入和输出有效。先检查区间并准入，再暂借完整输入。
    // 所有权登记成功前不写输出，输入不随结果移交。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let rule = rule(code, threshold)?;
            check_spans(ctx, &[span(regions, count)?, span(out, 1)?])?;
            context.has_room()?;
            let bytes = count.checked_mul(size_of::<Handle>()).ok_or(LIMIT)? as u64;
            let live = CONTROL.checked_add(bytes).ok_or(LIMIT)?;
            let rows = reserve(context, count, live)?;
            let value = with_input(regions, count, |handles| build::<TRACE>(context, handles, rule, rows, live))?;
            out.write(context.publish_work(value, live)?);
            Ok(())
        })
    }
}

/// @brief 按至少、恰好或奇数层规则选择开面，返回其闭包的精确代数区域。
/// @post 空族及正阈值超过项数得到空区域。单独共边不计为叠层面积。
/// 非法规则、容量、预算、取消或核验失败保留输出及原句柄。
/// @complexity 转接按项数线性计时空。常规分组 O(n log(n+1))，另计实际排列、
/// 候选、事件及位长。紧预算借用计量沿用内核的有界路径。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。非空 regions 由单一分配提供 count 个完整只读句柄，
/// 空表可传空指针。out 独占可写一个句柄。全部区间对齐、互斥且与上下文及其存储
/// 分离，前件维持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_region_coverage(
    ctx: *mut Opaque, regions: *const Handle, count: u32, code: u32, threshold: u32, out: *mut Handle,
) -> Status {
    // Safety：按上述前件转交相同输入和独占输出，仅取得成品。
    unsafe { submit::<false>(ctx, regions, count, code, threshold, out) }
}

/// @brief 与直接按层选面相同，额外交付每个有向子片的真实双侧层数及正长共段原边。
/// @post 成功同时交付几何、必要切点及目录。取消或失败无部分结果。
/// @complexity 除直接选面成本外按实际成品经过、来源及其排序计量。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。非空 regions 含单一分配内 count 个完整初始化的
/// 只读句柄，空表可传空指针。out 独占可写一个句柄。各区间对齐、互斥且与上下文
/// 及其内部存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_region_coverage(
    ctx: *mut Opaque, regions: *const Handle, count: u32, code: u32, threshold: u32, out: *mut Handle,
) -> Status {
    // Safety：同步借用和独占输出的前件与共用入口一致，选择带来源的报告。
    unsafe { submit::<true>(ctx, regions, count, code, threshold, out) }
}

/// 读一条正长子片。左右深度以实际选中面为左，标量随报告失效。
/// 常数次目录定位与精确解码，预取消仍可读，失败保持输出。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。out 对齐、独占可写一个记录，
/// 与上下文及其内部存储分离，前件维持至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_coverage_span(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, out: *mut Span,
) -> Status {
    // Safety：完整核对输出区间，借读成品记录后一次写入。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<Span>() as u64)?;
        out.write(record(context.get(owner)?, owner, piece, index)?);
        Ok(())
    }) }
}

/// 读取指定子片的一项输入位置、原边与相对方向。常数次定位与实际解码。
/// 下标越界保持输出，预取消仍可读。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。out 对齐且独占可写一个记录，
/// 与上下文及其存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_coverage_source(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, position: u64, out: *mut Source,
) -> Status {
    // Safety：先检查互斥输出，借用期间只读报告，完整成功才写回。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<Source>() as u64)?;
        out.write(source(context.get(owner)?, piece, index, position)?);
        Ok(())
    }) }
}

/// 将覆盖成品移至一个可用槽。成功使报告与标量失效，失败保留报告和输出。
/// 固定数量的登记和已有桶探测，预取消仍可移交。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。out 对齐且独占可写一个句柄，
/// 与上下文及其内部存储分离至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_take_coverage_region(
    ctx: *mut Opaque, owner: Handle, out: *mut Handle,
) -> Status {
    // Safety：核验输出后才尝试移动，所有可失败检查先于移出几何。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        out.write(context.take_traced_region(owner, TAKE, TraceKind::Coverage)?);
        Ok(())
    }) }
}
