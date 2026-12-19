//! 同帧代数投影并交的准入和移交。借入两个已签发目录，交付一份新的自持目录。
use super::{check,merge,super::{
    PublishedAlgebraicProjection as Image, encoding, entry, rows::{records,Source,Span}, super::Arena,
}};
use crate::{
    LineProjectionCost, error::{cancel_at,observe_at},
    publication::line_projection::ProjectionSetOperation as Op,region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_runtime::{BudgetedScratch,PreparedResult,ResourceLedger};

type Measured = (Image,LineProjectionCost);

impl Image {
    /// @brief 合并两份同帧代数投影的闭区间。相接视为相连，未覆盖的单点保留。
    /// @pre 精确有理锚与方向须分别相同，即使一侧为空。可重复借同一份输入。
    /// @post 同帧自持结果。帧不符返回 ContractMismatch。任何失败均无部分结果。
    /// @complexity 共 N 行时 O(N+1) 次真值比较，另计表达式、实际幅值和算术工作区。
    /// @thread_safety 两源只读，独占暂存，不保留输入借用。
    pub fn unite(&self, other: &Self) -> Result<Self> {
        self.unite_with_cancel(other,CancellationToken::empty())
    }

    /// 同帧闭并，可取消。
    pub fn unite_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.unite_with_cost(other,cancel).map(|(value,_)| value)
    }

    /// 闭并及实际受控成本。直接使用已发布参数，未重新投影原边。
    pub fn unite_with_cost(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Measured> {
        unite(self,other,cancel,0)
    }

    /// @brief 取两份同帧投影的普通闭交，包括仅在端点相接的单点。
    /// @pre 两帧各有理分量分别相同，允许同一份投影作两侧输入。
    /// @post 同帧自持结果。帧不符返回 ContractMismatch，取消或资源不足不交付部分结果。
    /// @complexity 共 N 行时 O(N+1) 次真值比较和临时索引，另计实际精确算术与字表。
    /// @thread_safety 两源只读，独占暂存，不保留输入借用。
    pub fn intersect(&self, other: &Self) -> Result<Self> {
        self.intersect_with_cancel(other,CancellationToken::empty())
    }

    /// 同帧闭交，可取消。
    pub fn intersect_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.intersect_with_cost(other,cancel).map(|(value,_)| value)
    }

    /// 闭交及实际受控成本。即使只有单点，结果也可继续按同帧运算。
    pub fn intersect_with_cost(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Measured> {
        intersect(self,other,cancel,0)
    }
}

/// 同帧闭并。外层控制不含已借的两个投影与取消状态。重复借用只计一次。
pub fn unite(a: &Image, b: &Image, cancel: CancellationToken<'_>, outer: u64) -> Result<Measured> {
    combine([a,b],Op::Union,cancel,outer)
}

/// 同帧闭交。外层控制同闭并。保留相接单点，计费及失败语义同 Rust 入口。
pub fn intersect(a: &Image, b: &Image, cancel: CancellationToken<'_>, outer: u64) -> Result<Measured> {
    combine([a,b],Op::Intersection,cancel,outer)
}

fn combine(inputs: [&Image;2], op: Op, cancel: CancellationToken<'_>, outer: u64) -> Result<Measured> {
    let ledger = budget(inputs,cancel,outer,WORKING_SET_LIMIT)?;
    execute(inputs,op,&ledger,cancel,|_| {},|| {})
}

pub(super) fn budget(inputs: [&Image;2], cancel: CancellationToken<'_>, outer: u64, limit: u64) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let borrowed = entry::borrowed_results(inputs[0],Some(inputs[1]),cancel)?;
    // 复用端点重放、目录、候选和冻结的固定控制。逆向三流的行与状态按同时活跃计。
    let local = size_of::<(
        [Result<Measured>;6], [BudgetedScratch<'_,Span<'_>>;4],
        [super::super::result::Directory<'_>;6], [Span<'_>;16], [Op;8], [Source<'_>;4],
        [usize;48], [bool;36], [Option<&[u32]>;12], [&Image;16],
    )>() as u64;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    ResourceLedger::new(borrowed,entry::fixed(outer.checked_add(local).ok_or_else(crate::error::capacity_error)?)?,limit,limit)
}

pub(super) fn execute(
    inputs: [&Image;2], op: Op, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let result = prepare(inputs,op,ledger,cancel,before_freeze);
    entry::finish(ledger,cancel,result.map(|owner| (owner,0)),before_commit)
}

fn prepare<'l>(
    inputs: [&Image;2], op: Op, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l,u32>> {
    use ErrorStage::{CandidateConstruction,CandidateValidation,Commit};
    let frame = entry::common_frame(inputs,cancel)?;
    observe_at(cancel,CandidateConstruction)?;
    let build = cancel_at(CandidateConstruction);
    let mut w = Arena::new(ledger,cancel).map_err(build)?;
    let rows = merge::collect(inputs,op,&mut w).map_err(build)?;
    let frozen = encoding::freeze(&mut w,frame,rows.as_slice(),records,before_freeze)
        .map_err(build)?;
    drop(w);
    observe_at(cancel,CandidateValidation)?;
    let validate = cancel_at(CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(validate)?;
    check::verify(&mut scratch,inputs,op,rows.as_slice(),frozen.as_slice()).map_err(validate)?;
    drop((scratch,rows));
    observe_at(cancel,Commit)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
