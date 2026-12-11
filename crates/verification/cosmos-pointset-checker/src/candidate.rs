use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

use crate::{
    PointSet, PointSetAdmission,
    bounds::{at, observe},
    check, point,
};

/// 只能由准入对象用自身账目建立的私有候选。建立后不再绑定其他输入或缓冲。
pub struct PointSetCandidate<'l, 'a> {
    admission: &'l PointSetAdmission<'a>,
    owner: BudgetedBuffer<'l, u64, Building>,
}

impl<'a> PointSetAdmission<'a> {
    /// 创建有效点数定容的候选。容量须不超过原始点数；申请先绑定本批账目。
    pub fn candidate(&self, count: u64) -> Result<PointSetCandidate<'_, 'a>> {
        observe(self.cancel, ErrorStage::CandidateConstruction)?;
        self.check_count(count)?;
        let stage = ErrorStage::CandidateConstruction;
        let layout = BufferLayout::for_capacity(count).map_err(at(stage))?;
        let owner = self.allocate(layout, stage)?;
        Ok(PointSetCandidate {
            admission: self,
            owner,
        })
    }
}

impl<'l, 'a> PointSetCandidate<'l, 'a> {
    /// 按值写入一项，O(1)。合法坐标、严格排序和完整集合语义由最终检查判定。
    pub fn append(&mut self, x: i32, y: i32) -> Result<()> {
        self.owner
            .loan()
            .append(point::pack(x, y))
            .map_err(at(ErrorStage::CandidateConstruction))
    }

    /// 切断所有写入能力并独立检查冻结载荷。最终凭据私有持有同一 owner；
    /// 生产者不能把仅仅借用了一段内容相等切片的检查结果用于其他缓冲。
    pub fn verify(self) -> Result<CheckedPointSet<'l, 'a>> {
        self.verify_after(|_| {})
    }

    fn verify_after(
        self,
        before_input_chunk: impl FnMut(usize),
    ) -> Result<CheckedPointSet<'l, 'a>> {
        let Self { admission, owner } = self;
        observe(admission.cancel, ErrorStage::CandidateConstruction)?;
        let expected = owner.capacity();
        let owner = owner
            .freeze(expected)
            .map_err(|(error, _owner)| error)
            .map_err(at(ErrorStage::CandidateConstruction))?;
        check::verify(admission, owner.as_slice(), before_input_chunk)
            .map_err(at(ErrorStage::CandidateValidation))?;
        Ok(CheckedPointSet { admission, owner })
    }
}

/// 完整独立检查签发的唯一凭据，绑定真实冻结候选以及它的准入对象。
///
/// ```compile_fail,E0599
/// use cosmos_pointset_checker::{PointBatch, PointSetAdmission};
/// let admitted = PointSetAdmission::admit(PointBatch::I32(&[]), None).unwrap();
/// let unchecked = admitted.candidate(0).unwrap();
/// let _ = unchecked.publish();
/// ```
pub struct CheckedPointSet<'l, 'a> {
    admission: &'l PointSetAdmission<'a>,
    owner: BudgetedBuffer<'l, u64, Frozen>,
}

impl CheckedPointSet<'_, '_> {
    /// 共享同一经检载荷，控制块取得后作最后一次取消裁决。
    /// 空候选也经过独立检查与裁决，只封账，无共享控制申请。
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

/// 只由已签发凭据调用。保留候选同一账目和取消绑定，空载荷原地封账。
/// 成功只移交已检载荷。失败回收实际持有，再由入口封账和报告。
pub(crate) fn publish_frozen(
    owner: BudgetedBuffer<'_, u64, Frozen>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
    capture_shared_failure: impl FnOnce(Error) -> Error,
) -> Result<PointSet> {
    let stage = ErrorStage::Commit;
    observe(cancel, stage)?;
    if owner.is_empty() {
        drop(owner);
        before_commit();
        observe(cancel, stage)?;
        ledger.seal().map_err(at(stage))?;
        return Ok(PointSet::default());
    }
    let prepared = owner.try_prepare_shared().map_err(|(error, retained)| {
        // 失败返回原 owner。Pending 已撤销，先记录实际申请点再释放载荷。
        let failure = capture_shared_failure(at(stage)(error));
        drop(retained);
        failure
    })?;
    before_commit();
    observe(cancel, stage)?;
    let words = prepared
        .finish_for_return()
        .map_err(|(error, _prepared)| error)
        .map_err(at(stage))?;
    Ok(PointSet::from_checked_words(words))
}

#[cfg(test)]
#[path = "candidate_tests.rs"]
mod tests;
