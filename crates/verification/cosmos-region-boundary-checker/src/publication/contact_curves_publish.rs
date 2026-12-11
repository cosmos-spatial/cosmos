use super::{
    PublishedContactCurve, PublishedContactCurves, RegionCoordinate, RegionRational,
    contact_curves_check, encode::Writer, numbers::Record, payload::Directory,
};
use crate::{error::{capacity_error, observe, require}, source::CheckedRegion};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{EventEdgeView, FragmentIntersectionPoint, MaterialMember, PrimitiveFragment};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_region_boundary::{RegionBoundaryGeometry, visit_contact_curve_candidates};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, PreparedResult, ResourceLedger};
use core::{mem::size_of, ops::Range};

/// 独检后冻结的同一载荷，移交前仍在调用账目内。
pub(crate) struct PreparedContactCurves<'l> {
    pub(super) words: PreparedResult<'l, u32>,
    pub(super) count: usize,
}

impl PreparedContactCurves<'_> {
    pub(crate) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedContactCurves> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(PublishedContactCurves::new(words, self.count))
    }
}

/// @brief 定容、写入并冻结曲段目录，由独立 Checker 核对冻结载荷后准备移交。
/// @pre 材料来自同批发布区域适配，分别绑定实际输入 0 和 1。
/// @post 移交对象仅持冻结的精确几何。任何失败先释放本阶段的受控资源。
/// @complexity C 为轮廓数，A 为原子边数，E 为子边数，L 为载荷字数。时间
/// O(C+A+E+L)，额外动态空间为 L 个受控载荷字及固定共享控制块。
/// @thread_safety 本次调用独占账目和构建期可写载荷，借用不可变材料。
pub(crate) fn prepare_contact_curves<'l>(
    inputs: [&CheckedRegion<'_>; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: fn(&mut [u32]),
) -> Result<PreparedContactCurves<'l>> {
    let (count, record_words) = encode_curves(inputs, None, 0, cancel)?;
    let total = count.checked_add(record_words).ok_or_else(capacity_error)?;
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
        require(encode_curves(inputs, Some(words), count, cancel)? == (count, total))?;
        before_freeze(words);
    }
    let frozen = owner.freeze(total).map_err(|(error, _owner)| error)?;
    let directory = Directory { count, words: frozen.as_slice() };
    contact_curves_check::verify(inputs, &directory, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(PreparedContactCurves { words, count })
}

fn encode_curves(
    [a, b]: [&CheckedRegion<'_>; 2],
    words: Option<&mut [u32]>,
    count: usize,
    cancel: CancellationToken<'_>,
) -> Result<(usize, usize)> {
    let mut writer = Writer::new(words, count, cancel);
    visit_contact_curve_candidates(a, b, cancel, |[start, end], geometry| {
        writer.begin_record()?;
        writer.geometry(geometry)?;
        writer.point(start)?;
        writer.point(end)
    })?;
    writer.finish()
}

/// 线弧控制已含通用共享结束段。这里另计本路径的候选遍历、写入和实际载荷核验。
pub(crate) fn contact_curve_publication_control_bytes() -> Result<u64> {
    let preparation = size_of::<(
        [&CheckedRegion<'_>; 4], [CancellationToken<'_>; 4], fn(&mut [u32]),
        BufferLayout<u32>, SharedControlLayout<u32>, LedgerSnapshot, [Directory<'_>; 2],
        [Option<&mut [u32]>; 2], Writer<'_, '_>, [Result<(usize, usize)>; 3], [usize; 12], [u64; 5],
    )>();
    let scan = size_of::<(
        [Option<EventEdgeView>; 2], [Option<PrimitiveFragment<'_, '_, '_>>; 2],
        [Option<i8>; 2], [Option<[MaterialMember; 2]>; 4], [Option<Range<usize>>; 2],
        [Option<bool>; 2], [usize; 12],
        [Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>; 6],
        [RegionBoundaryGeometry<'_, '_, '_>; 3], [Result<PublishedContactCurve<'_>>; 3],
        [Record<'_>; 2], [RegionCoordinate<'_>; 8], [RegionRational<'_>; 9], [Option<&[u32]>; 8],
    )>();
    u64::try_from(preparation + scan).map_err(|_| capacity_error())
}
