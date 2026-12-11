use crate::{
    PreparedSupport, PublishedSupport, SupportPoint,
    error::{observe, overflow, rejected, require},
    payload::read_point_row,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};

/// 普通交的孤立点集合，拥有冻结点目录及坐标幅值，不借用源支撑或账目。
pub struct PublishedSupportContacts {
    pub(super) count: usize,
    pub(super) words: SharedBuffer<u32>,
}

impl PublishedSupportContacts {
    /// 本结果的借用控制与实际持有的幅值分配。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        self.words.allocation_bytes().checked_add(core::mem::size_of::<Self>() as u64).ok_or_else(overflow)
    }
    /// 同步调用计量实际冻结载荷及共享控制区间。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.borrowed_allocation_ranges()
    }

    pub fn point_count(&self) -> usize {
        self.count
    }

    /// 按精确 `(x,y)` 字典序读取。越界返回 `None`。O(1)，只借用本结果。
    pub fn point(&self, index: usize) -> Option<SupportPoint<'_>> {
        ContactPayload { count: self.count, words: self.words.as_slice() }.point(index).ok()
    }
}

/// 前 count 字是连续点行的偏移。每行恰好写满其相邻偏移之间的空间。
pub(super) struct ContactPayload<'a> {
    pub(super) count: usize,
    pub(super) words: &'a [u32],
}

impl<'a> ContactPayload<'a> {
    pub(super) fn point(&self, index: usize) -> Result<SupportPoint<'a>> {
        let directory = self.words.get(..self.count).ok_or_else(rejected)?;
        let start = *directory.get(index).ok_or_else(rejected)? as usize;
        let end = directory.get(index + 1).map_or(self.words.len(), |offset| *offset as usize);
        require(start >= self.count && (index != 0 || start == self.count))?;
        read_point_row(self.words.get(start..end).ok_or_else(rejected)?)
    }
}

pub(super) struct FrozenContacts<'l> {
    count: usize,
    words: BudgetedBuffer<'l, u32, Frozen>,
}

impl<'l> FrozenContacts<'l> {
    pub(super) fn payload(&self) -> ContactPayload<'_> {
        ContactPayload { count: self.count, words: self.words.as_slice() }
    }

    pub(super) fn prepare(self) -> Result<PreparedContacts<'l>> {
        let words = self.words.try_prepare_shared().map_err(|(error, _owner)| error)?;
        Ok(PreparedContacts { count: self.count, words })
    }
}

pub(super) struct PreparedContacts<'l> {
    pub(super) count: usize,
    pub(super) words: PreparedResult<'l, u32>,
}

impl PreparedContacts<'_> {
    /// 同次暂存归还后才移交原载荷。取消时仍由本账目释放载荷及共享控制块。
    pub(super) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedSupportContacts> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(PublishedSupportContacts { count: self.count, words })
    }

    /// 曲段和孤点载荷均已独立核过。暂存归还后，仅作一次取消裁决和资源移交。
    pub(super) fn finish_with_curves(
        self, curves: PreparedSupport<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(PublishedSupport, PublishedSupportContacts)> {
        observe(cancel)?;
        let (curves, shape) = curves.into_parts();
        let Self { words: points, count } = self;
        let [curves, points] = PreparedResult::finish_two_for_return([curves, points])
            .map_err(|(error, _owners)| error)?;
        Ok((PublishedSupport::new(curves, shape), PublishedSupportContacts { count, words: points }))
    }
}

/// 在本账目内取得整个载荷，填充后冻结同一份存储供独立检查。
pub(super) fn freeze<'l>(
    count: usize,
    words: usize,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    fill: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<FrozenContacts<'l>> {
    let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel)?;
        fill(loan.as_mut_slice())?;
    }
    let words = owner.freeze(words).map_err(|(error, _owner)| error)?;
    Ok(FrozenContacts { count, words })
}
