use super::{bounds, compare::Keys, directory::Directory, verify, write,
    super::{PreparedRegion, PublishedRegion, payload::Payload, shape::Shape}};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

const MIN_EDGES: usize = 128;

/// @brief 为两份严格分离的无孔有界材料直接准备规范并集。
/// @pre 两侧为已签发线弧区域，使用同一次布尔调用的预算。小侧至多 32 个游走。
/// @post 原几何完整迁移，跨侧不增加必要点，仅重新编号并共享同一个无界外部分量。
/// @return 资格不足返回 None，已发生的申请、位宽、核对或取消错误原样返回。
/// @complexity N 个输入边点与成员、L 位最大分量许可。O(N) 次定宽盒操作、精确排名比较
/// 及 O(N) 个动态号槽。冻结空间另按实际几何字数计，工作区复用 O(L) 位。
pub(crate) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let sum = inputs[0].edge_count().checked_add(inputs[1].edge_count()).ok_or_else(capacity_error)?;
    if sum < MIN_EDGES { return Ok(None); }
    prepare_pair(inputs, ledger, cancel, before_freeze)
}

pub(super) fn prepare_pair<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let Some(separation) = bounds::certify(inputs.map(PublishedRegion::payload), ledger, cancel).map_err(validate)? else {
        return Ok(None);
    };
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let sources = separation.sources();
    let [a, b] = sources.each_ref().map(|input| input.shape);
    let add = |x: usize, y| x.checked_add(y).ok_or_else(capacity_error);
    let walks = add(a.walks, b.walks)?;
    let shape = Shape::from_counts(add(a.points, b.points)?, add(a.edges, b.edges)?, walks, add(walks, 1)?)?;
    let mut keys = Keys::new(sources, ledger, cancel).map_err(construct)?;
    let maps = Directory::new(&separation, &mut keys, ledger, cancel).map_err(construct)?;
    let words = write::write(sources, &maps, shape, None, cancel).map_err(construct)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel).map_err(construct)?;
        let output = loan.as_mut_slice();
        require(write::write(sources, &maps, shape, Some(output), cancel).map_err(construct)? == words)?;
        before_freeze(output);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    let data = Payload { shape, words: frozen.as_slice() };
    verify::check(&data, &separation, &maps, &mut keys, cancel).map_err(validate)?;
    drop(maps);
    drop(keys);
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(Some(PreparedRegion { words, shape }))
}

pub(crate) fn control_bytes() -> Result<u64> {
    let local = size_of::<(
        [Directory<'_>; 4], [bounds::Separation<'_>; 5], [Payload<'_>; 12],
        [PreparedRegion<'_>; 4], [Result<Option<PreparedRegion<'_>>>; 4],
        [BudgetedScratch<'_, [i64; 4]>; 4], [BudgetedScratch<'_, u32>; 12],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
        [cosmos_runtime::PreparedResult<'_, u32>; 4], [super::super::encode::Writer<'_, '_>; 5],
        [Shape; 8], [BufferLayout<u32>; 8], [CancellationToken<'_>; 16], [usize; 128], [i128; 36],
    )>() as u64;
    [local, super::compare::control_bytes(), super::super::empty_region_control_bytes()?,
        cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
