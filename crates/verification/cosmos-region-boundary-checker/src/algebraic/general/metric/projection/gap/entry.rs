//! 直接判限只交付内联次序。最短连接段单独冻结，沿用代数投影的完整移交。
use super::{audit, select, super::{
    PublishedAlgebraicProjection as Image, encoding, rows::{records,Source,Span},
    entry::{borrowed_results,common_frame,finish,fixed},super::Arena,
}};
use crate::{
    LineProjectionCost, error::{cancel_at,observe_at},region_boolean::WORKING_SET_LIMIT,
};
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_runtime::{PreparedResult,ResourceLedger};
use ErrorStage::{CandidateConstruction,CandidateValidation,Commit,InputValidation,ResourceAdmission};

type Threshold = (Option<Ordering>,LineProjectionCost);
type Connection = (Image,LineProjectionCost);

impl Image {
    /// @brief 比较同帧两份代数投影的最小欧氏间距与无符号整纳米限值。
    /// @pre 锚和方向四分量分别相同。即使为空，帧不一致也返回 ContractMismatch。
    /// @post 空输入无最近对，返回 None。接触间距为零。精确判序不使用舍入长度。
    /// @complexity 共 N 行时 O(N+1) 次精确比较，另计幅值及根式消元。不分配结果载荷。
    /// @thread_safety 同步只读。失败或取消不返回次序。
    pub fn compare_gap_nm(&self, other: &Self, limit_nm: u64) -> Result<Option<Ordering>> {
        self.compare_gap_nm_with_cancel(other,limit_nm,CancellationToken::empty())
    }

    /// 可取消的同帧实际间距判限。
    pub fn compare_gap_nm_with_cancel(
        &self, other: &Self, limit_nm: u64, cancel: CancellationToken<'_>,
    ) -> Result<Option<Ordering>> {
        self.compare_gap_nm_with_cost(other,limit_nm,cancel).map(|(value,_)| value)
    }

    /// 同时返回受控费用。内联结果的分配字节和重新投影的边数均为零。
    pub fn compare_gap_nm_with_cost(
        &self, other: &Self, limit_nm: u64, cancel: CancellationToken<'_>,
    ) -> Result<Threshold> {
        compare_gap(self,other,limit_nm,cancel,0)
    }

    /// @brief 返回同帧投影之间按参数递增的一条最短闭连接段。任一为空时取得同帧空集。
    /// @pre 两帧四个有理分量分别相同，可为同一个持有者。
    /// @post 有交取最小公共参数为单点。并列时取较小端最早的段，方向反转可改变选择。
    /// @complexity N 行时 O(N+1) 次精确比较，另计幅值、根式降层及所选两端冻结存储。
    /// @thread_safety 输入只读，结果自持。取消、预算或容量失败不交付部分结果。
    pub fn closest_span(&self, other: &Self) -> Result<Self> {
        self.closest_span_with_cancel(other,CancellationToken::empty())
    }

    /// 可取消的最短连接段，取得后可独立量取物理长度。
    pub fn closest_span_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.closest_span_with_cost(other,cancel).map(|(value,_)| value)
    }

    /// 同时给出实际受控峰值和冻结分配。直接消费原帧与两份投影，原边数为零。
    pub fn closest_span_with_cost(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Connection> {
        closest_span(self,other,cancel,0)
    }
}

/// 同帧投影精确判限。外层移交两个输入与取消状态后保留的费用在算术前准入。
pub fn compare_gap(
    a: &Image, b: &Image, limit_nm: u64, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Threshold> {
    let inputs = [a,b];
    let ledger = budget(inputs,cancel,outer,WORKING_SET_LIMIT)?;
    threshold(inputs,limit_nm,&ledger,cancel,|_| {},|| {})
}

/// 同帧最短段。外层费用同判限，计入结果冻结与交付之前的峰值。
pub fn closest_span(a: &Image, b: &Image, cancel: CancellationToken<'_>, outer: u64) -> Result<Connection> {
    let inputs = [a,b];
    let ledger = budget(inputs,cancel,outer,WORKING_SET_LIMIT)?;
    closest(inputs,&ledger,cancel,|_| {},|| {})
}

pub(super) fn budget(inputs: [&Image;2], cancel: CancellationToken<'_>, outer: u64, limit: u64) -> Result<ResourceLedger> {
    observe_at(cancel,InputValidation)?;
    let borrowed = borrowed_results(inputs[0],Some(inputs[1]),cancel)?;
    let local = size_of::<(
        [Result<Threshold>;6], [Result<Connection>;6], [Option<Span<'_>>;12], [Source<'_>;4],
        [super::super::AlgebraicProjectedInterval<'_>;6], [super::super::result::Directory<'_>;6],
        [super::super::super::Scalar;36], [&Image;16], [Option<Ordering>;12],
        [usize;48], [bool;16], [u64;8], [CancellationToken<'_>;8],
    )>() as u64;
    observe_at(cancel,ResourceAdmission)?;
    ResourceLedger::new(borrowed,fixed(outer.checked_add(local).ok_or_else(crate::error::capacity_error)?)?,limit,limit)
}

pub(super) fn threshold(
    inputs: [&Image;2], limit: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut Option<Ordering>), before_return: impl FnOnce(),
) -> Result<Threshold> {
    let evaluate = || {
        common_frame(inputs,cancel)?;
        observe_at(cancel,CandidateConstruction)?;
        let build = cancel_at(CandidateConstruction);
        let mut w = Arena::new(ledger,cancel).map_err(build)?;
        let mut actual = select::threshold(&mut w,inputs,limit).map_err(build)?;
        drop(w);
        before_check(&mut actual);
        observe_at(cancel,CandidateValidation)?;
        let validate = cancel_at(CandidateValidation);
        let mut scratch = Arena::new(ledger,cancel).map_err(validate)?;
        audit::threshold(&mut scratch,inputs,limit,actual).map_err(validate)?;
        Ok(actual)
    };
    let result: Result<_> = evaluate();
    ledger.seal()?;
    let actual = result?;
    let s = ledger.snapshot();
    let cost = LineProjectionCost {
        borrowed_bytes:s.borrowed, peak_controlled_bytes:s.high_water, projected_edge_count:0, result_allocation_bytes:0,
    };
    before_return();
    observe_at(cancel,Commit)?;
    Ok((actual,cost))
}

pub(super) fn closest(
    inputs: [&Image;2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Connection> {
    let prepared = prepare(inputs,ledger,cancel,before_freeze);
    finish(ledger,cancel,prepared.map(|owner| (owner,0)),before_commit)
}

fn prepare<'l>(
    inputs: [&Image;2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l,u32>> {
    let frame = common_frame(inputs,cancel)?;
    observe_at(cancel,CandidateConstruction)?;
    let build = cancel_at(CandidateConstruction);
    let mut w = Arena::new(ledger,cancel).map_err(build)?;
    let selected = select::closest(&mut w,inputs).map_err(build)?;
    let frozen = encoding::freeze(&mut w,frame,selected.as_slice(),records,before_freeze).map_err(build)?;
    drop(w);
    observe_at(cancel,CandidateValidation)?;
    let validate = cancel_at(CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(validate)?;
    audit::closest(&mut scratch,inputs,selected,frozen.as_slice()).map_err(validate)?;
    drop(scratch);
    observe_at(cancel,Commit)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
