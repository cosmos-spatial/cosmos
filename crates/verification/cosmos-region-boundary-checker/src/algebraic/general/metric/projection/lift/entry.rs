//! 自持普通投影的精确表示转换。原参数帧与区间均在原投影的同一个冻结分配中。
use super::{check,map,super::{
    PublishedAlgebraicProjection as Image,candidate::Packed,encoding,entry,super::{Arena,Scalar},
}};
use crate::{
    LineProjectionCost,LineProjectionFrameView,ProjectedInterval,PublishedLineProjection as Source,
    error::{cancel_at,capacity_error,observe_at},region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_runtime::{PreparedResult,ResourceLedger};
use ErrorStage::{CandidateConstruction,CandidateValidation,Commit,InputValidation,ResourceAdmission};

type Measured = (Image,LineProjectionCost);

impl Source {
    /// @brief 在原帧内将普通闭投影无损转为自持代数投影，可以与代数材料的同帧投影一起运算。
    /// @post 空集、孤点、每个间隙和所有二次端点的真值保持。返回后两份结果可分别释放。
    /// @complexity N 行需 O(N+1) 次精确运算，另计原始幅值、根式消元与结果字数。
    /// @thread_safety 同步借用当前投影，独占暂存。预算、容量或核验失败无部分结果。
    pub fn to_algebraic(&self) -> Result<Image> {
        self.to_algebraic_with_cancel(CancellationToken::empty())
    }

    /// 可取消版。失败不消费原投影，成功结果不再借用原投影的任何存储。
    pub fn to_algebraic_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<Image> {
        self.to_algebraic_with_cost(cancel).map(|(image,_)| image)
    }

    /// 另给出本次受控峰值、实际借入与结果分配。没有重新投影原边。
    pub fn to_algebraic_with_cost(&self, cancel: CancellationToken<'_>) -> Result<Measured> {
        from_ordinary(self,cancel,0)
    }
}

/// 库内转写。外层保留调用控制，原普通投影与真实取消状态在本层各计一次。
pub fn from_ordinary(source: &Source, cancel: CancellationToken<'_>, outer: u64) -> Result<Measured> {
    let ledger = budget(source,cancel,outer,WORKING_SET_LIMIT)?;
    execute(source,&ledger,cancel,|_| {},|| {})
}

pub(super) fn budget(
    source: &Source, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,InputValidation)?;
    let borrowed = source.allocation_bytes().checked_add(size_of::<Source>() as u64)
        .and_then(|n| n.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
    let control = size_of::<(
        [Result<Measured>;5], [ProjectedInterval<'_>;6], [LineProjectionFrameView<'_>;4],
        [Option<(cosmos_numeric::QuadraticBranch,Scalar)>;3],
        [Packed<'_>;3], [Scalar;32], [usize;24], [&Source;6], [CancellationToken<'_>;6],
    )>() as u64;
    let fixed = entry::fixed(outer.checked_add(control).ok_or_else(capacity_error)?)?;
    observe_at(cancel,ResourceAdmission)?;
    ResourceLedger::new(borrowed,fixed,limit,limit)
}

pub(super) fn execute(
    source: &Source, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let ready = prepare(source,ledger,cancel,before_freeze);
    entry::finish(ledger,cancel,ready.map(|value| (value,0)),before_commit)
}

fn prepare<'l>(
    source: &Source, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l,u32>> {
    observe_at(cancel,CandidateConstruction)?;
    let stage = cancel_at(CandidateConstruction);
    let mut w = Arena::new(ledger,cancel).map_err(stage)?;
    let frame = source.frame()?;
    let inputs = [frame.origin[0],frame.origin[1],frame.direction[0],frame.direction[1]].map(Into::into);
    let packed = map::collect(&mut w,source).map_err(stage)?;
    let frozen = encoding::freeze(&mut w,inputs,packed.spans.as_slice(),|r| packed.records(r),before_freeze)
        .map_err(stage)?;
    drop(w);
    observe_at(cancel,CandidateValidation)?;
    let audit = cancel_at(CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(audit)?;
    check::verify(&mut scratch,source,&packed,frozen.as_slice()).map_err(audit)?;
    drop((scratch,packed));
    observe_at(cancel,Commit)?;
    frozen.try_prepare_shared().map_err(|(error,_)| error)
}
