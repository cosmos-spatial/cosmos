use super::{Scale, check, fraction::{Fraction, FractionWords}, wide::{self, Wide}, write};
use crate::{error::{cancel_at, capacity_error, require}, publication::{
    PreparedRegion, PublishedRegionEdge, PublishedRegionGeometry, RegionPoint, RegionRational,
    encode::Writer, payload::Payload,
}, publication::similarity::numeric};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::mem::size_of;

/// @brief 以一个受控所有者签发保序的精确全弧正缩放。
/// @pre 源已发布且全弧。scale 通过完整的规范倍率准入，ledger 已计入本路径控制。
/// @post 定容结果冻结后由逆比例独立验签，所有暂存离开后方可从外层提交。
/// @complexity N 个记录、L 为最大实际数值位长，顺序扫描，最坏 O(NL³+J)，
/// J 是全部拓扑字数。唯一结果分配外只使用可选 O(L) 位数值暂存及固定控制量。
/// @thread_safety 源与参数只读，执行独占本次拥有者及算术区，无跨调用状态。
#[inline(never)]
pub(in crate::publication::similarity) fn prepare<'l>(
    source: &Payload<'_>, scale: Scale, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let admitted = cancel_at(ErrorStage::ResourceAdmission);
    let build = cancel_at(ErrorStage::CandidateConstruction);
    let bits = numeric::input_bits(source, cancel).map_err(admitted)?;
    let mut wide = Wide::new(bits, scale.linear.bits().max(scale.squared.bits()), ledger, cancel)?;
    let total = write::write(source, scale, &mut wide, None, cancel).map_err(build)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(total as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(total, 0, cancel).map_err(build)?;
        let output = loan.as_mut_slice();
        require(write::write(source, scale, &mut wide, Some(output), cancel).map_err(build)? == total)?;
        before_freeze(output);
    }
    let frozen = owner.freeze(total).map_err(|(error, _)| error)?;
    let shape = source.shape;
    let target = Payload { shape, words: frozen.as_slice() };
    check::verify(source, &target, scale, &mut wide, cancel).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    drop(wide);
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { words, shape })
}

pub(in crate::publication::similarity) fn control() -> Result<u64> {
    let local = size_of::<(
        [Payload<'_>; 6], [Writer<'_, '_>; 3], [PublishedRegionEdge<'_>; 8], [RegionPoint<'_>; 8],
        [PublishedRegionGeometry<'_>; 8], [RegionRational<'_>; 20], [Scale; 4], [Fraction; 16], [FractionWords; 6],
        [BudgetedBuffer<'_, u32, Building>; 3], [BudgetedBuffer<'_, u32, Frozen>; 3],
        [BufferLayout<u32>; 4], [usize; 32], [CancellationToken<'_>; 16],
    )>() as u64;
    local.checked_add(wide::control()).and_then(|n| n.checked_add(
        cosmos_support_checker::contour_event_numeric_leaf_bytes()?
    )).ok_or_else(capacity_error)
}
