use core::mem::size_of;

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{BufferLayout, SharedControlLayout, bitmap_storage_bytes};

use crate::{PointBatch, control};

pub(crate) const POINT_LIMIT: u64 = 10_000_000;
pub(crate) const BYTE_LIMIT: u64 = 16 * 1024 * 1024 * 1024;
// 单线程安全位置的最大工作段。一次二分查找至多 24 轮。
pub(crate) const CHUNK: usize = 256;

/// 只标注明确的职责。各低层失败的原因和已取得索引保持原值。
pub(crate) fn at(stage: ErrorStage) -> impl FnOnce(Error) -> Error {
    move |mut error| {
        error.stage = Some(stage);
        error
    }
}

pub(crate) fn observe(cancel: CancellationToken<'_>, stage: ErrorStage) -> Result<()> {
    if cancel.is_cancelled() {
        return Err(at(stage)(Error::new(ErrorCode::Cancelled)));
    }
    Ok(())
}

pub(crate) fn capacity() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

pub(crate) fn count64(len: usize) -> Result<u64> {
    u64::try_from(len).map_err(|_| capacity())
}

#[derive(Clone, Copy)]
pub(crate) struct Plan {
    pub sort_layout: BufferLayout<u64>,
    pub borrowed: u64,
    pub fixed: u64,
    pub dynamic_peak: u64,
    pub shared_bytes: u64,
    pub total: u64,
}

pub(crate) struct InputLayout {
    pub(crate) borrowed: u64,
    sort_layout: BufferLayout<u64>,
}

impl InputLayout {
    pub(crate) fn new(
        source: PointBatch<'_>,
        count: u64,
        cancellation: Option<&CancellationState>,
    ) -> Result<Self> {
        let state_bytes = cancellation.map_or(0, |_| size_of::<CancellationState>());
        let state_bytes = count64(state_bytes)?;
        let borrowed = count
            .checked_mul(count64(source.record_bytes())?)
            .and_then(|rows| rows.checked_add(state_bytes))
            .ok_or_else(capacity)?;
        let sort_layout = BufferLayout::<u64>::for_capacity(count)?;
        Ok(Self {
            borrowed,
            sort_layout,
        })
    }
}

impl Plan {
    /// 只按输入表示和点数形成上界，不扫描数据。三个排序 owner 各保留 n 个 u64。
    /// 复制时排序与 k 个结果槽重叠，随后排序整体归还，再分别取得位图和共享控制。
    /// k <= n，以 n 代入三个峰值分支；空批次没有动态共享控制。
    pub(crate) fn new(layout: InputLayout, count: u64, outer: u64) -> Result<Self> {
        let InputLayout {
            borrowed,
            sort_layout,
        } = layout;
        let words = sort_layout.allocation_bytes();
        let sort = words.checked_mul(3).ok_or_else(capacity)?;
        let marks = bitmap_layout(count)?.allocation_bytes();
        let shared = if count == 0 {
            0
        } else {
            SharedControlLayout::<u64>::for_type()?.allocation_bytes()
        };
        let dynamic_peak = words
            .checked_add(sort.max(marks).max(shared))
            .ok_or_else(capacity)?;
        let fixed = control::execution()?.checked_add(outer).ok_or_else(capacity)?;
        let fixed_and_input = borrowed.checked_add(fixed).ok_or_else(capacity)?;
        let total = fixed_and_input
            .checked_add(dynamic_peak)
            .ok_or_else(capacity)?;
        Ok(Self {
            sort_layout,
            borrowed,
            fixed,
            dynamic_peak,
            shared_bytes: shared,
            total,
        })
    }
}

pub(crate) fn bitmap_layout(count: u64) -> Result<BufferLayout<u8>> {
    BufferLayout::for_capacity(count64(bitmap_storage_bytes(count)?)?)
}
