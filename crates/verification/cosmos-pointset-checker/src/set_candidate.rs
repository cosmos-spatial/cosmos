use cosmos_foundation::{ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::BudgetedBuffer;

use crate::{
    PointSet, PointSetOperationAdmission,
    bounds::{at, observe},
    candidate::publish_frozen,
    point, set_check,
};

/// 可写候选由本次准入的账目定容建立。候选无法换绑其他运算或输入。
pub struct PointSetOperationCandidate<'l, 'a> {
    admission: &'l PointSetOperationAdmission<'a>,
    owner: BudgetedBuffer<'l, u64, Building>,
}

impl<'a> PointSetOperationAdmission<'a> {
    /// 按有效结果点数申请完整载荷。容量预检先于实际申请。
    /// 空结果不调用 System，制备失败后不留下存储。
    pub fn candidate(&self, count: u64) -> Result<PointSetOperationCandidate<'_, 'a>> {
        let stage = ErrorStage::CandidateConstruction;
        observe(self.cancel, stage)?;
        self.check_count(count)?;
        let layout = BufferLayout::for_capacity(count).map_err(at(stage))?;
        let owner = BudgetedBuffer::try_allocate(&self.ledger, layout).map_err(|error| {
            self.capture_request_error(at(stage)(error), layout.allocation_bytes())
        })?;
        Ok(PointSetOperationCandidate { admission: self, owner })
    }
}

impl<'l, 'a> PointSetOperationCandidate<'l, 'a> {
    /// 按值追加一个坐标对，耗时 O(1)。成员资格和顺序由冻结检查裁决。
    pub fn append(&mut self, x: i32, y: i32) -> Result<()> {
        self.owner.loan().append(point::pack(x, y))
            .map_err(at(ErrorStage::CandidateConstruction))
    }

    /// 先冻结实际候选再核对集合关系。通过后移交同一不可变载荷。
    pub fn verify(self) -> Result<CheckedPointSetOperation<'l, 'a>> {
        self.verify_after(
            || {},
            #[cfg(test)]
            &mut |_| {},
        )
    }

    fn verify_after(
        self,
        before_check: impl FnOnce(),
        #[cfg(test)] before_skip_checkpoint: &mut impl FnMut(usize),
    ) -> Result<CheckedPointSetOperation<'l, 'a>> {
        let Self { admission, owner } = self;
        let stage = ErrorStage::CandidateConstruction;
        observe(admission.cancel, stage)?;
        let expected = owner.capacity();
        let owner = owner.freeze(expected)
            .map_err(|(error, _owner)| at(stage)(error))?;
        before_check();
        set_check::verify(
            admission,
            owner.as_slice(),
            #[cfg(test)]
            before_skip_checkpoint,
        )
        .map_err(at(ErrorStage::CandidateValidation))?;
        Ok(CheckedPointSetOperation { admission, owner })
    }
}

/// 私有字段持有独立核验的冻结载荷，借用准入保存实际输入及运算身份。
/// 必须消费本次凭据并通过最后取消裁决，才可取得独立存活的结果。
pub struct CheckedPointSetOperation<'l, 'a> {
    admission: &'l PointSetOperationAdmission<'a>,
    owner: BudgetedBuffer<'l, u64, Frozen>,
}

impl CheckedPointSetOperation<'_, '_> {
    /// 共享控制计费后观察最后一次取消。空结果仅封账。
    pub fn publish(self) -> Result<PointSet> {
        self.publish_after(|| {})
    }

    fn publish_after(self, before_commit: impl FnOnce()) -> Result<PointSet> {
        let Self { admission, owner } = self;
        publish_frozen(owner, &admission.ledger, admission.cancel, before_commit, |error| {
            admission.capture_request_error(error, admission.shared_bytes())
        })
    }
}

#[cfg(test)]
#[path = "set_candidate_tests.rs"]
mod tests;
