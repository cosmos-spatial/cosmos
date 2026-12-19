//! 在同一条有理直线上改变参数帧。帧分量可重借原投影内的幅值。
use super::{check,map::{self,Change},super::{
    PublishedAlgebraicProjection as Image,candidate::Packed,encoding,entry,super::Arena,
}};
use crate::{
    LineProjectionCost,LineProjectionFrame,error::{cancel_at,observe_at},
    publication::line_projection::{frame_inputs,include_image_frame,validate_frame},
    region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_runtime::{PreparedResult,ResourceLedger};
use ErrorStage::{CandidateConstruction,CandidateValidation,Commit,InputValidation,ResourceAdmission};

type Measured = (Image,LineProjectionCost);

impl Image {
    /// @brief 保留同一直线上的实际占用，改变有理锚、方向或参数单位。
    /// @pre 帧分量规范，方向非零且两线重合，空集同样检查。违例为 ContractMismatch。
    /// @post 方向反转时行序和两端次序同时反转。结果自持，失败不返回部分结果。
    /// @complexity N 行需 O(N+1) 次端点运算，另计表达式、幅值及精确消元开销。
    /// 连续换帧可增加表达式大小，实际存储受容量与工作集约束。
    /// @thread_safety 只读本投影和帧，独占局部算术区。返回后可释放原输入。
    pub fn reframe(&self, frame: LineProjectionFrame<'_>) -> Result<Self> {
        self.reframe_with_cancel(frame,CancellationToken::empty())
    }

    /// 同一条直线上的可取消换帧。未提交的冻结载荷在失败时释放。
    pub fn reframe_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        self.reframe_with_cost(frame,cancel).map(|(value,_)| value)
    }

    /// 同时给出借用、受控峰值和结果费用，原始几何参与投影的边数为零。
    pub fn reframe_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Measured> {
        reframe(self,frame,cancel,0)
    }
}

/// 同线换帧。外层保留描述与调用控制，源、帧实际幅值及取消状态由本层重计。
pub fn reframe(
    source: &Image, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Measured> {
    let ledger = budget(source,frame,cancel,outer,WORKING_SET_LIMIT)?;
    execute(source,frame,&ledger,cancel,|_| {},|| {})
}

pub(super) fn budget(
    source: &Image, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,InputValidation)?;
    let bytes = entry::borrowed_results(source,None,cancel)?;
    let bytes = include_image_frame(bytes,source.0.as_slice(),frame)?;
    let local = size_of::<(
        [Result<Measured>;6], [Change;4], [[&[u32];2];4], [Packed<'_>;3], [super::super::super::Scalar;54],
        [super::super::AlgebraicProjectedInterval<'_>;4], [super::super::AlgebraicProjectionFrameView<'_>;4],
        [[usize;2];14], [usize;32], [CancellationToken<'_>;8], [&Image;8],
    )>() as u64;
    observe_at(cancel,ResourceAdmission)?;
    ResourceLedger::new(bytes,entry::fixed(outer.checked_add(local).ok_or_else(crate::error::capacity_error)?)?,limit,limit)
}

pub(super) fn execute(
    source: &Image, frame: LineProjectionFrame<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let prepared = prepare(source,frame,ledger,cancel,before_freeze);
    entry::finish(ledger,cancel,prepared.map(|value| (value,0)),before_commit)
}

fn prepare<'l>(
    source: &Image, frame: LineProjectionFrame<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l,u32>> {
    let mut digits = [[0;2];4];
    let target = frame_inputs(frame,&mut digits);
    observe_at(cancel,InputValidation)?;
    validate_frame(target,ledger,cancel)?;
    let validate = cancel_at(InputValidation);
    let mut w = Arena::new(ledger,cancel).map_err(validate)?;
    let change = Change::new(&mut w,source.frame()?.inputs(),target,map::rational).map_err(validate)?;
    observe_at(cancel,CandidateConstruction)?;
    let build = cancel_at(CandidateConstruction);
    let rows = map::collect(&mut w,source,change).map_err(build)?;
    let frozen = encoding::freeze(&mut w,target,rows.spans.as_slice(),|r| rows.records(r),before_freeze)
        .map_err(build)?;
    drop(w);
    observe_at(cancel,CandidateValidation)?;
    let audit = cancel_at(CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(audit)?;
    check::verify(&mut scratch,source,target,&rows,frozen.as_slice()).map_err(audit)?;
    drop((scratch,rows));
    observe_at(cancel,Commit)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
