//! 整批圆端材料与真实边界的间距。各行保持独立，不先对输入作正则并。
use super::{
    CONTROL, Context, Handle, LIMIT, Object, Opaque, Result, RoundSupport, Status, Support,
    bridge, check_spans, decode, kernel, reserve, span, with_input, work,
};
use crate::{ffi::query::capacity_bytes, status::INTERNAL};
use cosmos_api::{BoundaryGap, RegionConnectivity, RegionRoundSupportGaps, RoundSupportPlacement};
use std::mem::{size_of, size_of_val};

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Gap {
    placement: u32,
    gap_kind: u32,
    lower_nm: u32,
}

const COST: u64 = CONTROL + size_of::<(
    [cosmos_api::Result<RegionConnectivity<'static>>; 3],
    [cosmos_api::Result<RegionRoundSupportGaps<'static>>; 4],
    [Vec<Gap>; 4], [Gap; 6], [Option<BoundaryGap>; 5], [Option<RoundSupportPlacement>; 5],
    [cosmos_api::RegionRef<'static>; 4], [usize; 24], [u32; 8],
)>() as u64;

/// 使用显式码表。仅整数确值和严格开区间有数值，零不能单独表示相遇。
pub(super) fn placement_code(placement: RoundSupportPlacement) -> u32 {
    use RoundSupportPlacement::*;
    match placement {
        Empty => 0,
        StrictlyInside => 1,
        CoveredWithContact => 2,
        Straddles => 3,
        Touches => 4,
        Disjoint => 5,
    }
}

pub(super) fn gap_code(gap: BoundaryGap) -> (u32,u32) {
    match gap {
        BoundaryGap::NoPair => (0, 0),
        BoundaryGap::ExactNm(n) => (1, n),
        BoundaryGap::BetweenNm { lower_nm } => (2, lower_nm),
        BoundaryGap::BeyondLimit => (3, 0),
    }
}

fn encode(placement: RoundSupportPlacement, gap: BoundaryGap) -> Gap {
    let (gap_kind, lower_nm) = gap_code(gap);
    Gap { placement: placement_code(placement), gap_kind, lower_nm }
}

/// 两个阶段重计同一份原材料与取消状态。建目录时整个转换表留在上层，
/// 测距时只留下容量余量。目标目录与结果表都在复制给调用方之前释放。
fn evaluate(
    context: &Context, object: &Object, rows: &Vec<RoundSupport>,
    staged: &mut Vec<Gap>, live: u64, limit_nm: u32,
) -> Result<()> {
    if !staged.is_empty() || staged.capacity() < rows.len() { return Err(INTERNAL); }
    let capacity = capacity_bytes(rows);
    let covered = object.borrowed(None)?;
    let outer = context.outer(covered, live.checked_add(capacity).ok_or(LIMIT)?)?;
    let index = bridge::boundary_connectivity(object.region_ref()?, outer, context.cancel()).map_err(kernel)?;
    let tail = capacity.checked_sub(size_of_val(rows.as_slice()) as u64).ok_or(INTERNAL)?;
    let outer = context.outer(covered, live.checked_add(tail).ok_or(LIMIT)?)?;
    let report = bridge::round_boundary_gaps(&index, rows, limit_nm, outer, context.cancel()).map_err(kernel)?;
    if report.placements().len() != rows.len() { return Err(INTERNAL); }
    for i in 0..rows.len() {
        context.check_cancel()?;
        let placement = report.placements().get(i).ok_or(INTERNAL)?;
        let gap = report.get(i).ok_or(INTERNAL)?;
        staged.push(encode(placement, gap));
    }
    Ok(())
}

/// @brief 按原序计算每个加宽支撑相对普通或代数区域的整项位置和最小边界间距。
/// @pre 同 round_union 的有效支撑和直径。整纳米上限含等号。零径校验后视为空项。
/// @post 真实边界含孔壁。无点对和严格超限各有专用码。空批仍核身份，失败不改写输出。
/// @complexity 一次单侧连通及一次批量测距。另计闭盒候选、阈值二分和精确位长，
/// 稠密时可能二次。转换与写回按输入项数线性，工作集含完整暂存。
/// # Safety
/// 创建线程串行独占本 DLL 存活上下文。非空输入和输出分别在单一分配内，
/// 对齐且均有 count 项。输入完整初始化且只读，输出独占可写，两者彼此分离，
/// 与上下文及其内部存储分离至同步返回。空批允许空指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boundary_gaps(
    ctx: *mut Opaque, region: Handle, input: *const Support, count: u32, limit_nm: u32, out: *mut Gap,
) -> Status {
    // Safety：先确认跨度、区域及整批存储。输入借用限于转换回调。最终取消裁决后
    // 只复制非空、长度已核的独占暂存，不在调用方数组里逐行进行可失败操作。
    unsafe {
        work(ctx, |context| {
            let n = count as usize;
            let raw = span(input, n)?;
            let dest = span(out, n)?;
            let live = COST.checked_add(raw.len() as u64).and_then(|v| v.checked_add(dest.len() as u64)).ok_or(LIMIT)?;
            check_spans(ctx, &[raw, dest])?;
            let object = context.get(region)?;
            object.region_ref()?;
            context.outer(0, live)?;
            if n == 0 { return context.check_cancel(); }

            let mut staged = reserve::<Gap>(context, n, live)?;
            let live = live.checked_add(capacity_bytes(&staged)).ok_or(LIMIT)?;
            let mut rows = reserve::<RoundSupport>(context, n, live)?;
            with_input(input, n, |items| -> Result<()> {
                for &row in items {
                    context.check_cancel()?;
                    rows.push(decode(row)?);
                }
                Ok(())
            })?;
            evaluate(context, object, &rows, &mut staged, live, limit_nm)?;
            if staged.len() != n { return Err(INTERNAL); }
            context.check_cancel()?;
            staged.as_ptr().copy_to_nonoverlapping(out, n);
            Ok(())
        })
    }
}
