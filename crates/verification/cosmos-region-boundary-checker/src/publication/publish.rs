use super::{PublishedRegion, encode, payload::Payload, shape::Shape, verify};
use crate::{CheckedRegionBoundaryNumbering, error::{cancel_at, capacity_error, observe, require}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_runtime::{BudgetedBuffer, LedgerState, PreparedResult, ResourceLedger,resource_entry_control_cost,shared_result_control_cost};
use core::mem::size_of;

#[path = "window.rs"]
pub(crate) mod window;
#[path = "cross_profile.rs"]
pub(crate) mod cross_profile;
#[path = "orthogonal_strips.rs"]
pub(crate) mod orthogonal_strips;

/// 规划本入口的精确动态申请峰值，含载荷和共享控制块。调用方将原借用与固定控制、
/// 退出成本另计入同次调用账目。定容扫描记录和成员，不遍历数值幅值，不分配。
pub fn region_publication_allocation_bytes(
    checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    Ok(Plan::new(checked, cancel)?.allocation_bytes)
}

/// @brief 按稳定编号将已检规范边界迁移到自持 Region，保持其精确几何与拓扑。
/// 已检来源可为严格边界、显式轮廓填充或按请求认证的双输入正则布尔结果。
/// @pre 账目专供本次调用，进入时为 Open 且只登记静态退出额度，不含动态责任。
/// 调用方将尚存的输入、候选和暂存借用登记至 B，将本入口固定控制及退出成本登记至 E，
/// 其中预算缓冲及共享结束段的固定部分沿用 Runtime 的 `shared_result_control_cost`。
/// @post 封存并逐项核对真实载荷后按同一所有权链移交；结果及其后续释放不借用来源或账目。
/// @complexity 时间 O(D+J+L)，D 为记录数、J 为成员数、L 为精确幅值字数。
/// 动态空间 O(D+J+L) 字和一个固定大小控制块，检查只用固定栈控制。
/// @thread_safety 本调用独占账目和构建期载荷。最后一次取消检查在控制块取得后，
/// 其后只有提交和不可失败的结果移交。
pub fn publish_region(
    checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    publish(checked, ledger, cancel, |_| {}, || {})
}

fn publish(
    checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let entry_cancel = observe(cancel);
    let snapshot = ledger.snapshot();
    if snapshot.state != LedgerState::Open || snapshot.used != snapshot.exit || snapshot.pending != 0 {
        entry_cancel?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = entry_cancel.and_then(|()| attempt(checked, ledger, cancel, before_freeze, before_commit));
    if result.is_err() {
        // 私有持有物已先释放并退账，seal 保留高水和原业务错误。
        ledger.seal()?;
    }
    result
}

fn attempt(
    checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let prepared = prepare(checked, ledger, cancel, before_freeze)?;
    before_commit();
    prepared.finish(cancel)
}

/// 冻结载荷已由 Checker 逐项核对。结果仍在本次账目，未提交或外借。
pub(crate) struct PreparedRegion<'l> {
    pub(super) words: PreparedResult<'l, u32>,
    pub(super) shape: Shape,
}

impl PreparedRegion<'_> {
    /// 调用方已释放所有暂存。完成最后一次取消观察后只移交相同载荷。
    pub(crate) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedRegion> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(PublishedRegion::new(words, self.shape))
    }
}

/// @brief 准备恰含一个无成员无界分量的规范空区域。
/// @pre 调用方已从业务合同确认没有面积边界，并按本次实际借用和固定控制建立账目。
/// @post 目录和无界分量按正常读路径核对。实际载荷与共享块只在此账中申请。
/// @complexity 固定三个载荷字和一个共享控制块。最后取消仍由 PreparedRegion::finish 观察。
pub(crate) fn prepare_empty_region<'l>(
    ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<PreparedRegion<'l>> {
    observe(cancel)?;
    let shape=Shape::from_counts(0,0,0,1)?;
    let layout=BufferLayout::<u32>::for_capacity(3)?;
    let mut owner=BudgetedBuffer::try_allocate(ledger,layout)?;
    {
        let mut loan=owner.loan();
        loan.fill_to(layout.capacity(),0,cancel)?;
        let mut writer=encode::Writer::new(Some(loan.as_mut_slice()),shape.records,cancel);
        writer.begin_record()?;
        writer.word(0)?; // 无界分量
        writer.word(0)?; // 无边界成员
        require(writer.finish()?==(shape.records,layout.capacity()))?;
    }
    let frozen=owner.freeze(layout.capacity()).map_err(|(error,_)|error)?;
    let payload=Payload {shape,words:frozen.as_slice()};
    payload.verify_directory()?;
    let exterior=payload.component(0)?;
    require(matches!(exterior.kind,cosmos_region_boundary::RegionComponentKind::Exterior)
        && exterior.member_count()==0)?;
    observe(cancel)?;
    let words=frozen.try_prepare_shared().map_err(|(error,_)|error)?;
    Ok(PreparedRegion {words,shape})
}

pub(crate) fn empty_region_control_bytes()->Result<u64> {
    let local=size_of::<(
        [PreparedRegion<'_>;3],[Result<PreparedRegion<'_>>;2],
        [Shape;3],[BufferLayout<u32>;3],[encode::Writer<'_,'_>;2],[Payload<'_>;2],
        [super::PublishedRegionComponent<'_>;2],[CancellationToken<'_>;4],[usize;8],
    )>() as u64;
    resource_entry_control_cost::<u32>()?.checked_add(shared_result_control_cost::<u32>()?)
        .and_then(|n|n.checked_add(local)).ok_or_else(capacity_error)
}

pub(crate) fn prepare<'l>(
    checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let plan = Plan::new(checked, cancel)?;
    observe(cancel)?;
    let snapshot = ledger.snapshot();
    let required = snapshot.borrowed.checked_add(snapshot.used)
        .and_then(|total| total.checked_add(snapshot.pending))
        .and_then(|fixed| fixed.checked_add(plan.allocation_bytes)).ok_or_else(capacity_error)?;
    if required > snapshot.reserved {
        return Err(Error::new(ErrorCode::BudgetExceeded));
    }

    let mut owner = BudgetedBuffer::try_allocate(ledger, plan.payload)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(plan.payload.capacity(), 0, cancel)?;
        let words = loan.as_mut_slice();
        let written = encode::encode(checked.candidate(), plan.shape, Some(words), cancel)?;
        require(written == plan.payload.capacity())?;
        before_freeze(words);
    }
    let frozen = owner.freeze(plan.payload.capacity()).map_err(|(error, _owner)| error)?;
    let data = Payload { shape: plan.shape, words: frozen.as_slice() };
    verify::verify(&data, checked.candidate(), cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(PreparedRegion { words, shape: plan.shape })
}

struct Plan {
    shape: Shape,
    payload: BufferLayout<u32>,
    allocation_bytes: u64,
}

impl Plan {
    fn new(checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>, cancel: CancellationToken<'_>) -> Result<Self> {
        observe(cancel)?;
        let source = checked.candidate();
        let shape = Shape::new(source)?;
        let words = encode::encode(source, shape, None, cancel)?;
        let payload = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| capacity_error())?)?;
        let control = SharedControlLayout::<u32>::for_type()?.allocation_bytes();
        let allocation_bytes = payload.allocation_bytes().checked_add(control).ok_or_else(capacity_error)?;
        Ok(Self { shape, payload, allocation_bytes })
    }
}

#[cfg(test)]
#[path = "publish_test.rs"]
mod tests;
