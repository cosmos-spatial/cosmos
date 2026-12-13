//! 线网、圆笔和直边多边形的批导入及只读结果表。
mod industrial;
mod mesh;
mod network;
mod round_union;
mod round_trace;

use super::{CONTROL, Opaque, span, query::{capacity_bytes, check_spans, reserve}};
use crate::{abi::MAX_GRID_BATCH, context::Context, status::{LIMIT, RANGE, Result}};
use std::{mem::size_of, ops::Range};

pub(crate) use mesh::mesh_dimension;

pub(super) const TABLE_CONTROL: u64 = CONTROL + size_of::<([u64; 128], [Vec<u64>; 5])>() as u64;

#[repr(C)]
pub(crate) struct Row {
    values: [u64; 13],
}

pub(super) fn output<T>(ctx: *mut Opaque, out: *mut T) -> Result<()> { check_spans(ctx, &[span(out, 1)?]) }

/// Safety：out 指向由调用者独占的数组。只在全批成功、已验证容量后写入。
pub(super) unsafe fn write_rows<T>(
    ctx: *mut Opaque, context: &Context, first: u64, count: u32, total: usize, out: *mut T,
    mut read: impl FnMut(usize) -> Result<T>,
) -> Result<()> {
    let count = count as usize;
    if count > MAX_GRID_BATCH { return Err(LIMIT); }
    check_spans(ctx, &[span(out, count)?])?;
    let first = first as usize;
    let end = first.checked_add(count).filter(|&v| v <= total).ok_or(RANGE)?;
    let mut staged = reserve(context, count, TABLE_CONTROL + (count * size_of::<T>()) as u64)?;
    for index in first..end {
        staged.push(read(index)?);
    }
    if count != 0 {
        // Safety：已有完整暂存与可写互斥输出，两者存活并各有 count 条。
        unsafe { staged.as_ptr().copy_to_nonoverlapping(out, count) };
    }
    Ok(())
}

fn input_outer<T>(context: &Context, live: u64, converted: &Vec<T>) -> Result<u64> {
    // 原始 C 记录和临时 owner 的容量余量仍活。复用内核对有效转换记录的扣账。
    let tail = capacity_bytes(converted) - size_of_val(converted.as_slice()) as u64;
    context.outer(0, live.checked_add(tail).ok_or(LIMIT)?)
}

/// 地址已验证。只读角色允许别名，同一原始字节仅记一次。
fn union_bytes<const N: usize>(mut spans: [Range<usize>; N]) -> u64 {
    spans.sort_unstable_by_key(|item| item.start);
    let mut end = 0;
    let mut size = 0u64;
    for span in spans {
        size += span.end.saturating_sub(span.start.max(end)) as u64;
        end = end.max(span.end);
    }
    size
}
