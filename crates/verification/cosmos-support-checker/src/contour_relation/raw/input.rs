use super::control;
use crate::{
    complete_events::with_complete_contour_events,
    error::{observe, overflow},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{CompleteEventMerge, ContourInput, PrimitiveFragment, try_sort};
use cosmos_memory::typed_scratch_allocation_bytes;
use cosmos_numeric::RationalRef;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::{size_of, size_of_val};

type AddressRange = [usize; 2];

pub(super) struct BatchSize {
    pub(super) fragments: usize,
    pub(super) component_bits: [u64; 2],
    pub(super) borrowed_bytes: u64,
}

/// 已计量的只读原始批次。片段总数及位长上界仅用于该借用内的轮廓。
pub struct RawContourBatch<'s, 'a, 'n, 'd> {
    contours: &'s [ContourInput<'a, 'n, 'd>],
    size: BatchSize,
}

impl<'s, 'a, 'n, 'd> RawContourBatch<'s, 'a, 'n, 'd> {
    /// @brief 为此批轮廓计算完整事件的输入容量种子和实际借用范围并集。
    /// @param contours 同一坐标合同内的批次，允许空批次。
    /// @param limit 准备阶段的受控工作集上限。
    /// @param caller_control 准备时仍活跃的调用方固定控制字节。
    /// @param cancel 同步准备阶段的取消信号。
    /// @return 本批轮廓的借用和计量结果。已知超额、容量错误及取消各自返回。
    /// @post 准备暂存全部归还，调用方可按实际借用并集建立几何阶段账目。
    /// @complexity R 为非空借用区间数。时间 O(R log(R+1))，额外存储 R 个地址对。
    pub fn measure(
        contours: &'s [ContourInput<'a, 'n, 'd>],
        limit: u64,
        caller_control: u64,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        let adapter = u64::try_from(size_of::<(
            Self, Result<Self>, &[ContourInput<'_, '_, '_>], CancellationToken<'_>,
            [u64; 3], Result<u64>,
        )>()).map_err(|_| overflow())?;
        let extra = caller_control.checked_add(adapter).ok_or_else(overflow)?;
        let size = measure(contours, limit, extra, cancel)?;
        Ok(Self { contours, size })
    }

    pub fn contours(&self) -> &'s [ContourInput<'a, 'n, 'd>] {
        self.contours
    }

    pub fn borrowed_bytes(&self) -> u64 {
        self.size.borrowed_bytes
    }

    /// @brief 使用计量时的原轮廓建立完整闭盒事件，暂存仅在同步消费函数中借出。
    /// @pre 同次几何账目已计入固定控制及本批实际借用字节。
    /// @post 消费期间事件与计量绑定在同一批次，所有事件暂存在返回前归还。
    /// @complexity 沿用 [`with_complete_contour_events`]。
    pub fn with_complete_events<T>(
        &self,
        ledger: &ResourceLedger,
        cancel: CancellationToken<'_>,
        consume: impl FnOnce(&CompleteEventMerge<'_, '_, '_, '_, '_>) -> Result<T>,
    ) -> Result<T> {
        with_complete_contour_events(
            self.contours, self.size.fragments, self.size.component_bits, ledger, cancel, consume,
        )
    }

    pub(crate) fn component_bits(&self) -> [u64; 2] {
        self.size.component_bits
    }

}

/// @brief 准入准备先覆盖所有出现，再求同时借用的实际字节并集。
/// @pre 借用在两次扫描以及排序期间均保持有效，地址只用于比较范围。
/// @post 地址槽在进入几何阶段以前归还。别名或部分重合的区域只计一次。
/// @complexity R 为非空借用区间数，每个片段产生常数项。时间 O(R log(R+1))，
/// 额外存储 R 个地址对。首遍每接纳一个范围，就核对当前逐出现上界、固定控制与
/// 同容量地址表的完整请求。首次超额立即退出，首遍成功后才申请地址表。
pub(super) fn measure(
    contours: &[ContourInput<'_, '_, '_>],
    limit: u64,
    extra_control: u64,
    cancel: CancellationToken<'_>,
) -> Result<BatchSize> {
    observe(cancel)?;
    let fixed = control::preparation_bytes()?.checked_add(extra_control).ok_or_else(overflow)?;
    let budget_exceeded = || Error::new(ErrorCode::BudgetExceeded);
    let available = limit.checked_sub(fixed).ok_or_else(budget_exceeded)?;
    let mut range_count = 0usize;
    let mut conservative_bytes = 0u64;
    let (fragments, component_bits) = scan(contours, cancel, |[start, end]| {
        range_count = range_count.checked_add(1).ok_or_else(overflow)?;
        conservative_bytes = add_span(conservative_bytes, end - start)?;
        // 采用与后续申请相同的完整布局。覆盖随范围登记只增，超额无需扫描后续输入。
        let address_bytes = typed_scratch_allocation_bytes::<AddressRange>(range_count)?;
        let covered = conservative_bytes.checked_add(address_bytes).ok_or_else(overflow)?;
        if covered > available {
            return Err(budget_exceeded());
        }
        Ok(())
    })?;
    let ledger = ResourceLedger::new(conservative_bytes, fixed, limit, limit)?;
    let borrowed = (|| {
        observe(cancel)?;
        let mut ranges = BudgetedScratch::try_allocate(&ledger, range_count)?;
        scan(contours, cancel, |range| ranges.push(range))?;
        unique_bytes(ranges.as_mut_slice(), cancel)
    })();
    let sealed = ledger.seal();
    let borrowed_bytes = borrowed?;
    sealed?;
    Ok(BatchSize { fragments, component_bits, borrowed_bytes })
}

/// 单轮廓几何容量只读取自己的分量，整批借用的计量仍由 `measure` 持有。
pub(super) fn contour_bits(
    contour: &ContourInput<'_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<[u64; 2]> {
    let (_, bits) = scan(core::slice::from_ref(contour), cancel, |_| Ok(()))?;
    Ok(bits)
}

/// 嵌入字段随对象计入其字节范围。每个指针字段仅扫描其实际可读范围。
fn scan(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(AddressRange) -> Result<()>,
) -> Result<(usize, [u64; 2])> {
    observe(cancel)?;
    record(contours, &mut visit)?;
    let mut fragments = 0usize;
    let mut carrier_bits = 1;
    let mut endpoint_bits = 1;
    for contour in contours {
        observe(cancel)?;
        if contour.fragments.is_empty() {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        record(contour.fragments, &mut visit)?;
        fragments = fragments.checked_add(contour.fragments.len()).ok_or_else(overflow)?;
        for &fragment in contour.fragments {
            observe(cancel)?;
            let (carrier, endpoints) = match fragment {
                PrimitiveFragment::Segment { line, endpoints } => ([line.a, line.b, line.c], endpoints),
                PrimitiveFragment::Arc { circle, endpoints, .. } => {
                    ([circle.h, circle.k, circle.radius_squared], endpoints)
                }
            };
            for value in carrier {
                carrier_bits = carrier_bits.max(rational(value, &mut visit)?);
            }
            for point in endpoints {
                for scalar in [point.x, point.y] {
                    record(scalar, &mut visit)?;
                    endpoint_bits = endpoint_bits.max(rational(scalar.center(), &mut visit)?);
                    if let Some(root) = scalar.radicand() {
                        endpoint_bits = endpoint_bits.max(rational(root, &mut visit)?);
                    }
                }
            }
        }
    }
    Ok((fragments, [carrier_bits, endpoint_bits]))
}

fn rational(
    value: &RationalRef<'_, '_>,
    visit: &mut impl FnMut(AddressRange) -> Result<()>,
) -> Result<u64> {
    record(value, visit)?;
    let numerator = value.numerator().magnitude();
    record(numerator.limbs(), visit)?;
    let denominator = value.denominator();
    record(denominator.limbs(), visit)?;
    Ok(numerator.bit_len().max(denominator.bit_len()))
}

fn record<T: ?Sized>(value: &T, visit: &mut impl FnMut(AddressRange) -> Result<()>) -> Result<()> {
    let bytes = size_of_val(value);
    if bytes != 0 {
        let start = core::ptr::from_ref(value).addr();
        let end = start.checked_add(bytes).ok_or_else(overflow)?;
        visit([start, end])?;
    }
    Ok(())
}

fn unique_bytes(ranges: &mut [AddressRange], cancel: CancellationToken<'_>) -> Result<u64> {
    try_sort(ranges, |left, right| {
        observe(cancel)?;
        Ok(left.cmp(right))
    })?;
    let mut bytes = 0;
    let mut last_end = 0;
    for &[start, end] in ranges.iter() {
        observe(cancel)?;
        // 已处理区间中的最右端是唯一可能截去当前区间前缀的位置。
        bytes = add_span(bytes, end.saturating_sub(start.max(last_end)))?;
        last_end = last_end.max(end);
    }
    Ok(bytes)
}

fn add_span(bytes: u64, span: usize) -> Result<u64> {
    bytes.checked_add(u64::try_from(span).map_err(|_| overflow())?).ok_or_else(overflow)
}
