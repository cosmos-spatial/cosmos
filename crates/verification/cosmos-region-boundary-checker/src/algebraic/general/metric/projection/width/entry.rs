//! 以一次工作账完成只读最小宽度查询。候选与独立检查不共享活动算术值。
use super::{
    ProjectionMinimum, ProjectionWidthKind as Kind, check, input::Input, ordinary::Ordinary,
    super::{PublishedAlgebraicProjection as Image, entry::fixed, rows::Source, super::{Arena,Scalar}},
};
use crate::{
    LineProjectionCost, PublishedLineProjection as Line, RegionCoordinate,
    error::{cancel_at,capacity_error,observe_at}, region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage::*,Result};
use cosmos_region_boundary::line_projection;
use cosmos_runtime::ResourceLedger;

type Answer = Option<ProjectionMinimum>;
type Measured = (Answer,LineProjectionCost);

macro_rules! width_methods {
    ($source:ty, $query:ident, $variant:ident) => {
        impl $source {
            /// @brief 定位最窄正占用或最窄内部间隙，精确比较其长度与整纳米限值。
            /// @pre 仅在本份投影的有理帧上取宽度。相切孤点不算正占用，仍可分隔间隙。
            /// @post 无适用行时为 None。返回最早原始下标、同宽总数和判限次序。
            /// 区间号传给 interval，间隙号传给 gap。换向时最早位置可能变化。
            /// @complexity N 行共 O(N+1) 次精确操作，另计根式和位长，不分配结果载荷。
            /// @thread_safety 同步借读输入。取消或资源失败不交付局部最优值。
            pub fn compare_minimum_width_nm(&self, kind: Kind, limit_nm: u64) -> Result<Answer> {
                self.compare_minimum_width_nm_with_cancel(kind,limit_nm,CancellationToken::empty())
            }

            /// 比较最小物理宽度，检查取消直至提交。
            pub fn compare_minimum_width_nm_with_cancel(
                &self, kind: Kind, limit_nm: u64, cancel: CancellationToken<'_>,
            ) -> Result<Answer> {
                self.compare_minimum_width_nm_with_cost(kind,limit_nm,cancel).map(|v|v.0)
            }

            /// 同时给出借用量与受控峰值。内联结果不分配新载荷，也不重新投影原边。
            pub fn compare_minimum_width_nm_with_cost(
                &self, kind: Kind, limit_nm: u64, cancel: CancellationToken<'_>,
            ) -> Result<Measured> {
                $query(self,kind,limit_nm,cancel,0)
            }
        }

        /// 供上层桥接时传入已扣除投影和取消状态借用的外层开销。
        pub fn $query(
            source: &$source, kind: Kind, limit_nm: u64, cancel: CancellationToken<'_>, outer: u64,
        ) -> Result<Measured> {
            let input = Input::$variant(source);
            let ledger = budget(input,cancel,outer,WORKING_SET_LIMIT)?;
            execute(input,kind,limit_nm,&ledger,cancel,|_| {},|| {})
        }
    };
}

width_methods!(Line,ordinary_minimum_width,Ordinary);
width_methods!(Image,algebraic_minimum_width,Algebraic);

pub(super) fn budget(
    input: Input<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,InputValidation)?;
    let (body,payload) = match input {
        Input::Ordinary(x) => (size_of::<Line>(),x.allocation_bytes()),
        Input::Algebraic(x) => (size_of::<Image>(),x.allocation_bytes()),
    };
    let borrowed = payload.checked_add(body as u64)
        .and_then(|x|x.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
    let local = size_of::<(
        [Result<Measured>;6], [Answer;12], [Kind;8], [Input<'_>;8], [CancellationToken<'_>;8],
        [RegionCoordinate<'_>;24], [crate::ProjectedInterval<'_>;4], [crate::ProjectionGap<'_>;4],
        [super::super::AlgebraicProjectedInterval<'_>;4], [super::super::AlgebraicProjectionGap<'_>;4],
        [crate::LineProjectionFrameView<'_>;4], [super::super::AlgebraicProjectionFrameView<'_>;4],
        [Source<'_>;4], [Ordinary<'_>;4], [Scalar;56], [usize;64], [u64;12],
    )>() as u64;
    observe_at(cancel,ResourceAdmission)?;
    let control = fixed(outer.checked_add(local).ok_or_else(capacity_error)?)?;
    ResourceLedger::new(borrowed,control,limit,limit)
}

pub(super) fn execute(
    input: Input<'_>, kind: Kind, limit_nm: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut Answer), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let assess = || -> Result<Answer> {
        observe_at(cancel,CandidateConstruction)?;
        let build = cancel_at(CandidateConstruction);
        let mut w = Arena::new(ledger,cancel).map_err(build)?;
        let candidate = match input {
            Input::Ordinary(p) => line_projection::minimum_width(&mut w,Ordinary(p),kind,limit_nm,cancel),
            Input::Algebraic(p) => line_projection::minimum_width(&mut w,Source(p),kind,limit_nm,cancel),
        }.map_err(build)?;
        drop(w);
        let mut answer = candidate.map(|(first_index,tie_count,order)| ProjectionMinimum {first_index,tie_count,order});
        before_check(&mut answer);
        observe_at(cancel,CandidateValidation)?;
        let audit = cancel_at(CandidateValidation);
        let mut scratch = Arena::new(ledger,cancel).map_err(audit)?;
        check::verify(&mut scratch,input,kind,limit_nm,answer).map_err(audit)?;
        Ok(answer)
    };
    let result = assess();
    ledger.seal()?;
    let answer = result?;
    let s = ledger.snapshot();
    let cost = LineProjectionCost {
        borrowed_bytes:s.borrowed, peak_controlled_bytes:s.high_water,
        projected_edge_count:0, result_allocation_bytes:0,
    };
    before_commit();
    observe_at(cancel,Commit)?;
    Ok((answer,cost))
}
