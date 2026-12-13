//! 已发布异宽材料的来源读取及区域移交。预取消不影响现有报告的读取与归还。
use super::{TABLE_CONTROL, output};
use crate::{
    abi::{Handle, MAX_GRID_BATCH}, allocations::Registration, ffi::{Opaque, call, query::check_spans, span},
    object::Object, status::{LIMIT, RANGE, Result, Status}, views::round_contact::{self, Contact},
    views::round_trace::{BooleanSpan, Span, boolean_record, boolean_sources, record, report, sources},
};
use std::mem::size_of;

const READ: u64 = TABLE_CONTROL + size_of::<(
    [cosmos_api::RoundBoundarySpan<'_>; 4], [Span; 3], [usize; 32],
)>() as u64;
const BOOLEAN_READ: u64 = TABLE_CONTROL + size_of::<(
    [cosmos_api::RoundBooleanSpan<'_>; 4], [BooleanSpan; 3], [usize; 32],
)>() as u64;
const CONTACT_READ: u64 = TABLE_CONTROL + size_of::<(
    [cosmos_api::RoundIntersectionCurve<'_>; 4], [cosmos_api::RoundIntersectionPoint<'_>; 4],
    [Contact; 3], [usize; 32],
)>() as u64;
const CONTACT_TAKE: u64 = TABLE_CONTROL + size_of::<(
    [Object; 4], [Registration; 3], [cosmos_api::RoundIntersectionTrace; 3],
    [cosmos_api::AlgebraicOrdinaryIntersection; 3], [usize; 32], Handle,
)>() as u64;
const TAKE: u64 = TABLE_CONTROL + size_of::<(
    [Object; 4], [Registration; 3], [cosmos_api::RoundUnionTrace; 3], [usize; 32], Handle,
)>() as u64;

// 区域移交只处理单批或双批的一种边界报告，沿用原有移交包络。
const _: () = assert!(size_of::<cosmos_api::RoundBooleanTrace>() <= size_of::<cosmos_api::RoundUnionTrace>());

/// @brief 读取一条解析子片的端点、载体、拓扑和来源数，位置从零开始。
/// @post 标量借用至报告移交或释放。编号越界、预算或句柄失败不写回。
/// @complexity 常数次目录定位加实际数值视图解码。
/// # Safety
/// 本 DLL 存活上下文由创建线程串行独占。out 有效、对齐、可独占写入一条记录，
/// 与上下文及内部存储分离。这些条件保持至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_trace_span(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, out: *mut Span,
) -> Status {
    // Safety：校验输出、报告身份及双索引后一次写回，C 端不持有内核地址。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, READ + size_of::<Span>() as u64)?;
        let trace = report(context.get(owner)?)?;
        out.write(record(trace, owner, piece, index)?);
        Ok(())
    }) }
}

/// @brief 读取子片覆盖原号中的连续范围。空读仍核对报告、行和起始位置。
/// @complexity O(count) 复制及一条子片的解码，无动态暂存。失败不部分写回。
/// # Safety
/// 本 DLL 存活上下文由创建线程串行独占。非空 out 在单一分配内，对齐、
/// 有效且独占可写 count 个 u32，与上下文和所持存储分离直至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_trace_sources(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, first: u64, count: u32, out: *mut u32,
) -> Status {
    // Safety：独占输出及上下文满足单批约定，指定唯一一列。
    unsafe { copy_sources(ctx, owner, first, count, out, READ, |object| {
        sources(report(object)?, piece, index)
    }) }
}

/// 读取双批成品上的正长子片。精确标量随本报告移交或销毁而失效。
/// 固定次数目录定位，另计标量解码。失败不写回，预取消仍可读取。
/// # Safety
/// 本 DLL 的活上下文由创建线程串行独占。out 对齐并可独占写入一条记录，
/// 与上下文及内部存储分离，保持有效至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boolean_span(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, out: *mut BooleanSpan,
) -> Status {
    // Safety：先核完整输出与报告位置，所有字段均就绪后一次写回。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, BOOLEAN_READ + size_of::<BooleanSpan>() as u64)?;
        out.write(boolean_record(context.get(owner)?, owner, piece, index)?);
        Ok(())
    }) }
}

/// 读取左列或右列的局部原号。先核验所选列的完整区间，失败保持输出。
/// 目录定位和标量解码后 O(count) 复制，无动态申请。空列仅允许从零空读。
/// # Safety
/// 本 DLL 的活上下文由创建线程串行独占。非空输出在单一分配内，对齐，
/// 可独占写入 count 个 u32，和上下文及内部存储分离，持续有效至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boolean_sources(
    ctx: *mut Opaque, owner: Handle, piece: u64, index: u64, side: u32, first: u64, count: u32, out: *mut u32,
) -> Status {
    // Safety：双批入口保证相同的独占访问。保留原始侧号，校验后才取该列。
    unsafe { copy_sources(ctx, owner, first, count, out, BOOLEAN_READ, |object| {
        boolean_sources(object, piece, index, side)
    }) }
}

/// 读取普通交的余曲或孤点，维度内从零编号。只借用本报告内的精确标量。
/// 目录定位和标量解码后一次写回，失败保持输出，预取消仍可读。
/// # Safety
/// 创建线程串行独占本 DLL 的活上下文。out 对齐并可独占写入一条记录，
/// 和上下文及内部存储分离，所有前件保持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_contact(
    ctx: *mut Opaque, owner: Handle, dimension: i32, index: u64, out: *mut Contact,
) -> Status {
    // Safety：先检查输出与工作集，再借用已核的接触行。调用者只得到位置描述。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTACT_READ + size_of::<Contact>() as u64)?;
        out.write(round_contact::record(context.get(owner)?, owner, dimension, index)?);
        Ok(())
    }) }
}

/// 从指定接触行的左列或右列读取连续原号，空读也核对位置。
/// 一次行定位和解码后 O(count) 复制，不展开两侧配对，失败不写回。
/// # Safety
/// 创建线程串行独占本 DLL 的活上下文。非空输出在单一分配中、对齐、独占可写
/// count 个 u32，与上下文及内部存储分离。所有前件持续至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_contact_sources(
    ctx: *mut Opaque, owner: Handle, dimension: i32, index: u64, side: u32, first: u64, count: u32, out: *mut u32,
) -> Status {
    // Safety：调用者保证独占输出。取列的借用只在上下文调用期间有效。
    unsafe { copy_sources(ctx, owner, first, count, out, CONTACT_READ, |object| {
        round_contact::sources(object, dimension, index, side)
    }) }
}

/// 移交整份代数普通交并销毁原号目录。使用一个空槽，失败时原报告仍然有效。
/// 仅定位固定数量的几何登记范围，无新申请。已请求取消时仍可移交。
/// # Safety
/// 本 DLL 的活上下文由创建线程串行独占。out 对齐、有效且独占可写一个句柄，
/// 与上下文及内部存储分离，调用方保持这些前件至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_take_round_intersection(
    ctx: *mut Opaque, owner: Handle, out: *mut Handle,
) -> Status {
    // Safety：核验唯一输出，所有可失败的登记检查均在移出几何前完成。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        out.write(context.take_round_intersection(owner, CONTACT_TAKE)?);
        Ok(())
    }) }
}

/// # Safety
/// 调用者保证创建线程独占本 DLL 的活上下文。非空输出在单一分配内且对齐，
/// 可独占写入 count 项，与上下文及内部存储分离，存活至返回。
unsafe fn copy_sources(
    ctx: *mut Opaque, owner: Handle, first: u64, count: u32, out: *mut u32, fixed: u64,
    select: impl FnOnce(&Object) -> Result<&[u32]>,
) -> Status {
    // Safety：先核验完整输出及来源范围。实际复制来自已核报告的连续只读切片。
    // 零项时不执行指针操作，允许空指针。
    unsafe { call(ctx, |context| {
        let count = count as usize;
        if count > MAX_GRID_BATCH { return Err(LIMIT); }
        check_spans(ctx, &[span(out, count)?])?;
        context.outer(0, fixed + (count * size_of::<u32>()) as u64)?;
        let ids = select(context.get(owner)?)?;
        let first = usize::try_from(first).map_err(|_| RANGE)?;
        let end = first.checked_add(count).ok_or(RANGE)?;
        let part = ids.get(first..end).ok_or(RANGE)?;
        if count != 0 { part.as_ptr().copy_to_nonoverlapping(out, count); }
        Ok(())
    }) }
}

/// @brief 原样移交合成的区域，成功使报告及其标量失效。失败保留报告与输出。
/// @complexity 只处理固定数量的登记范围，不重新合成或遍历边界。
/// # Safety
/// 本 DLL 存活上下文由创建线程串行独占。out 对齐、独占可写一个有效句柄，
/// 与上下文和所持存储分离，调用方维持这些条件至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_take_round_region(
    ctx: *mut Opaque, owner: Handle, out: *mut Handle,
) -> Status {
    // Safety：移交前核验唯一输出，所有可失败操作均在摘除报告之前结束。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        out.write(context.take_traced_region(owner, TAKE, crate::context::TraceKind::Round)?);
        Ok(())
    }) }
}
