//! 每次圆行程查询只持有一次独占借用，各局部行表按原输入重新初始化。

use crate::error::{cancel_at, rejected};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{arc_profile::Exact, foot_coordinate};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(in crate::segment_profile) struct Scratch<'l,'c> {
    owner: Option<BudgetedScratch<'l,u32>>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
}

impl<'l,'c> Scratch<'l,'c> {
    pub(in crate::segment_profile) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { owner:None,ledger,cancel }
    }

    /// 单调用内只按需要升级一次。返回的切片只覆盖当前阶段的活动长度。
    fn borrow(&mut self, count: usize) -> Result<&mut [u32]> {
        if self.owner.as_ref().is_none_or(|v| v.as_slice().len() < count) {
            // 先归还旧存储，再单独申请新存储。失败不再有旧表可用。
            drop(self.owner.take());
            self.owner = Some(BudgetedScratch::try_allocate_filled(self.ledger,count,0u32,self.cancel)
                .map_err(cancel_at(ErrorStage::ResourceAdmission))?);
        }
        self.owner.as_mut().ok_or_else(rejected)?.as_mut_slice().get_mut(..count).ok_or_else(rejected)
    }

    pub(super) fn roots(&mut self) -> Result<&mut [u32]> { self.borrow(Exact::words()?) }
    pub(super) fn distances(&mut self) -> Result<&mut [u32]> {
        self.borrow(foot_coordinate::circular_distance_words()?)
    }
}
