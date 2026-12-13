//! 双批成品边界的实际原料及方向。只消费二维真值跳变处的规范游程。
mod labels;
mod verify;
#[cfg(test)]
mod tests;

use super::*;
use super::super::overlay;
use crate::algebraic::{AlgebraicBoundaryPieceView, general::{boolean::with_area, topology::Coverage}};
use cosmos_intersection::MaterialBooleanOperation as Op;

/// 某批在成品边上的全部原始出现。该批材料在成品有向边右侧时为反向。
#[derive(Clone,Copy)]
pub struct RoundBoundarySources<'a> {
    pub sources: &'a [u32],
    pub reversed: bool,
}

/// 同一段成品边界的几何和两个输入角色。某侧并集在这里没有边界时该列为 None。
pub struct RoundBooleanSpan<'a> {
    pub geometry: AlgebraicBoundaryPieceView<'a>,
    pub left: Option<RoundBoundarySources<'a>>,
    pub right: Option<RoundBoundarySources<'a>>,
}

pub struct PublishedRoundBooleanTrace(directory::Storage);

impl PublishedRoundBooleanTrace {
    pub fn region(&self) -> &PublishedAlgebraicRegion { &self.0.region }
    pub fn into_region(self) -> PublishedAlgebraicRegion { self.0.region }
    /// 库内同步登记八个物理范围，不借出给 C。地址只在报告存活期间有效。
    pub fn borrowed_allocation_ranges(&self) -> cosmos_foundation::Result<[[usize; 2]; 8]> {
        self.0.borrowed_allocation_ranges()
    }
    pub fn span_count(&self,piece:usize) -> Option<usize> { self.0.span_count(piece) }

    /// 借用当前片的解析载体、精确端点和有序来源列。两个编号均检查边界。
    pub fn span(&self,piece:usize,index:usize) -> Option<RoundBooleanSpan<'_>> {
        let (geometry,words) = self.0.span_data(piece,index)?;
        let [left,right] = columns(words)?;
        Some(RoundBooleanSpan { geometry,left,right })
    }
}

/// 左列长度、两列反向位、左列原号、右列原号。空列没有方向。
fn columns(words:&[u32]) -> Option<[Option<RoundBoundarySources<'_>>;2]> {
    let [count,bits,ids @ ..] = words else { return None; };
    if ids.is_empty() || *bits > 3 { return None; }
    let (l,r) = ids.split_at_checked(*count as usize)?;
    if (l.is_empty() && bits & 1 != 0) || (r.is_empty() && bits & 2 != 0) { return None; }
    Some([
        (!l.is_empty()).then_some(RoundBoundarySources { sources:l, reversed:bits & 1 != 0 }),
        (!r.is_empty()).then_some(RoundBoundarySources { sources:r, reversed:bits & 2 != 0 }),
    ])
}

#[derive(Clone,Copy)]
pub(super) struct Sides<'a,'l> {
    split: usize,
    lengths: [usize;2],
    coverage: &'a Coverage<'l,2>,
}

/// @brief 在同次正则布尔运算中取成品有向边界的原料来源。
/// @pre 两侧各至多 u32::MAX 项，输入约定及拼接错误位置同双批布尔。
/// @post 只列出各批真实边界上的正长经过，不计内部覆盖缝。空成品无目录。
/// @complexity 额外线性访问排列记录，按外露且相关的经过排序 O(S log(S+1))。
/// @thread_safety 同步只读借用，允许重叠切片。预算、容量、核验与取消失败不部分交付。
pub fn trace_round_batches_boolean(
    inputs: [&[RoundSupport];2], op: Op, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedRoundBooleanTrace> {
    validate_sizes(inputs.map(<[RoundSupport]>::len),cancel)?;
    let ledger = budget(inputs,cancel,outer,WORKING_SET_LIMIT)?;
    execute(inputs,op,cancel,&ledger,|| {})
}

fn budget(
    inputs: [&[RoundSupport];2], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    // 双批控制已含二、三份结果移交。只增加来源子片、两列游标和绑定控制。
    let extra = size_of::<(
        [Sides<'_,'_>; 8], [Op; 4], [Result<Option<Pending<'_>>>; 4],
        [Result<PublishedRoundBooleanTrace>; 4], [Buffer<'_,[u32;3]>; 4],
        [BudgetedScratch<'_,[usize;2]>; 4], [[Option<RoundBoundarySources<'_>>;2]; 6],
        [[i64;2]; 8], [usize; 60], [u32; 32],
    )>() as u64;
    let fixed = super::directory_control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    overlay::budget(inputs,cancel,fixed,limit)
}

fn execute(
    inputs: [&[RoundSupport];2], op: Op, cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<PublishedRoundBooleanTrace> {
    let pending = overlay::with_overlay(inputs,Some(op),cancel,ledger, |g,f,a,coverage,split| {
        let sides = Sides { split, lengths:inputs.map(<[RoundSupport]>::len), coverage };
        with_area(g,f,a,coverage,ledger,|g,b,runs,region| {
            let (index,selected) = encode::prepare(a,b,runs,f,Some(sides),ledger,cancel)?;
            let knots = erosion::prepare_points(g,a,selected.as_slice(),ledger)?;
            Ok(Pending { region,index,knots })
        }).map_err(cancel_at(ErrorStage::CandidateConstruction))
    }).map(Option::flatten);
    super::finish(pending,cancel,ledger,before_commit).map(PublishedRoundBooleanTrace)
}
