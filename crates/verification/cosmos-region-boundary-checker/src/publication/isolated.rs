use super::{RegionCoordinate, RegionPoint, RegionRational, encode::Writer, payload::Payload, shape::Shape};
use crate::{error::{capacity_error, observe, require}, source::CheckedRegion};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{FragmentIntersectionPoint, MaterialMember, RefinedHalfEdgeView};
use cosmos_memory::{BufferLayout, SharedBuffer, SharedControlLayout};
use cosmos_region_boundary::visit_isolated_contact_candidates;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, LedgerSnapshot, PreparedResult, ResourceLedger};
use core::mem::size_of;

#[path = "isolated_check.rs"]
mod check;

/// 独立核验后移交的普通交孤立点。精确坐标的只读视图仅借本结果，投入运算的区域可先释放。
pub struct PublishedIsolatedContacts {
    words: SharedBuffer<u32>,
    count: usize,
}

impl PublishedIsolatedContacts {
    pub(super) fn new(words: SharedBuffer<u32>, count: usize) -> Self {
        Self { words, count }
    }

    pub fn point_count(&self) -> usize { self.count }

    /// 返回已发布载荷与拥有者的完整受控借用费用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        self.words.allocation_bytes().checked_add(core::mem::size_of::<Self>() as u64).ok_or_else(capacity_error)
    }
    /// 同步调用计量实际冻结载荷及共享控制区间。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.borrowed_allocation_ranges()
    }

    /// 按精确字典序中的位置借出点。O(1)，越界返回 `None`。
    pub fn point(&self, index: usize) -> Option<RegionPoint<'_>> {
        let data = Payload { shape: Shape::points_only(self.count), words: self.words.as_slice() };
        data.point(index).ok()
    }

    #[cfg(test)]
    pub(crate) fn allocation_bytes(&self) -> u64 { self.words.allocation_bytes() }
}

/// 只在几何独检与冻结核对均成功后形成；同一缓冲尚在当前调用账目内。
pub(crate) struct PreparedIsolatedContacts<'l> {
    pub(super) words: PreparedResult<'l, u32>,
    pub(super) count: usize,
}

impl PreparedIsolatedContacts<'_> {
    pub(crate) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedIsolatedContacts> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(PublishedIsolatedContacts::new(words, self.count))
    }
}

/// @brief 定容、独占写入、冻结并独立核对孤立点，取得共享控制后将原载荷交给终裁。
/// @pre 两份材料来自同一次适配，分别绑定实际发布区域和共同布局。
/// @post 返回尚未发布的同一份冻结载荷；Checker 标记已释放。
/// @complexity 两趟候选扫描的额外空间 O(1)。L 为载荷字数，V 为顶点数，
/// 动态存储使用受控的 L 个载荷字、V 个 Checker 字节和一个共享控制块。
pub(crate) fn prepare_isolated_contacts<'l>(
    inputs: [&CheckedRegion<'_>; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: fn(&mut [u32]),
) -> Result<PreparedIsolatedContacts<'l>> {
    let (count, point_words) = encode_points(inputs, None, 0, cancel)?;
    let total = count.checked_add(point_words).ok_or_else(capacity_error)?;
    let payload = BufferLayout::for_capacity(u64::from(u32::try_from(total).map_err(|_| capacity_error())?))?;
    let control = SharedControlLayout::<u32>::for_type()?.allocation_bytes();
    let snapshot = ledger.snapshot();
    let required = snapshot.borrowed.checked_add(snapshot.used)
        .and_then(|bytes| bytes.checked_add(snapshot.pending))
        .and_then(|bytes| bytes.checked_add(payload.allocation_bytes()))
        .and_then(|bytes| bytes.checked_add(control)).ok_or_else(capacity_error)?;
    if required > snapshot.reserved {
        return Err(Error::new(ErrorCode::BudgetExceeded));
    }

    let mut owner = BudgetedBuffer::try_allocate(ledger, payload)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(total, 0, cancel)?;
        let words = loan.as_mut_slice();
        require(encode_points(inputs, Some(words), count, cancel)? == (count, total))?;
        before_freeze(words);
    }
    let frozen = owner.freeze(total).map_err(|(error, _owner)| error)?;
    let data = Payload { shape: Shape::points_only(count), words: frozen.as_slice() };
    check::verify(inputs, &data, ledger, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(PreparedIsolatedContacts { words, count })
}

fn encode_points(
    [a, b]: [&CheckedRegion<'_>; 2],
    words: Option<&mut [u32]>,
    count: usize,
    cancel: CancellationToken<'_>,
) -> Result<(usize, usize)> {
    let mut writer = Writer::new(words, count, cancel);
    visit_isolated_contact_candidates(a, b, cancel, |point| {
        writer.begin_record()?;
        writer.point(point)
    })?;
    writer.finish()
}

/// 共享结束段已计入线弧固定控制。本项增加封存和核验同在时的控制槽，批量数据独立计量。
pub(crate) fn isolated_publication_control_bytes() -> Result<u64> {
    let preparation = size_of::<(
        [&CheckedRegion<'_>; 2], fn(&mut [u32]), Shape, BufferLayout<u32>, SharedControlLayout<u32>,
        LedgerSnapshot, Payload<'_>, [Option<&mut [u32]>; 2], Writer<'_, '_>,
        [Result<(usize, usize)>; 3], [usize; 8], [u64; 5],
    )>();
    let verification = size_of::<(
        [BudgetedScratch<'_, u8>; 2], Result<BudgetedScratch<'_, u8>>,
        [Option<RefinedHalfEdgeView>; 2], [Option<[MaterialMember; 2]>; 2],
        [Result<RegionPoint<'_>>; 2], [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 3],
        [RegionCoordinate<'_>; 6], [RegionRational<'_>; 6], [Option<&[u32]>; 4], [usize; 16],
    )>();
    u64::try_from(preparation + verification).map_err(|_| capacity_error())
}
