use super::{
    draft::{Draft, Roots}, number::Maps, qualification::{self, Cut}, verify, write,
    super::{plan::LocalDomain, shells::Shells, super::{PreparedRegion, PublishedRegion, payload::Payload,
        separate::compare::Keys, shape::Shape}},
};
use crate::error::require;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::CircleCrossingCapacity;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch};
use core::mem::size_of;

/// @brief 直接生成局部三圆差集的已核、尚未提交结果。
/// @pre 局部域的真实源、闭盒邻接和账目已绑定，外部分离。
/// @return 资格不明时交回通用局部处理，构造/预算/取消/核验错误原样传播。
pub(in crate::publication::pad_difference) fn prepare<'l>(
    domain: &LocalDomain<'_, '_, 'l>, layers: &[Shells<'_>; 2], cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let ledger = domain.ledger();
    let sources = domain.inputs().map(PublishedRegion::payload);
    let Some(cuts) = qualification::certify(domain, layers, cancel)? else { return Ok(None); };
    let groups = cuts.as_slice().len();
    let draft = Draft::build(&sources, cuts.as_slice(), ledger, cancel)?;
    let mut keys = Keys::for_arcs(draft.widths(cancel)?, ledger, cancel)?;
    let maps = Maps::build(&draft, &mut keys, ledger, cancel)?;
    let shape = Shape::from_counts(4 * groups, 4 * groups, groups, groups + 1)?;
    let count = write::encode(&draft, &maps, shape, None, cancel)?;
    let mut output = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(count as u64)?)?;
    {
        let mut loan = output.loan();
        loan.fill_to(count, 0, cancel)?;
        let target = loan.as_mut_slice();
        require(write::encode(&draft, &maps, shape, Some(target), cancel)? == count)?;
        before_freeze(target);
    }
    let frozen = output.freeze(count).map_err(|(e, _)| e)?;
    verify::check(&Payload { shape, words: frozen.as_slice() }, &sources, cuts.as_slice(), &maps, &mut keys, cancel)?;
    drop(maps);
    drop(keys);
    drop(draft);
    drop(cuts);
    let words = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
    Ok(Some(PreparedRegion { shape, words }))
}

pub(in crate::publication::pad_difference) fn control_bytes() -> u64 {
    size_of::<(
        [Draft<'_, '_, '_>; 3], [Cut; 8], [Maps<'_>; 3], [CircleCrossingCapacity; 4], [Payload<'_>; 8],
        [BudgetedScratch<'_, Cut>; 4], [Roots<'_>; 4], [BudgetedScratch<'_, [usize; 2]>; 4],
        [BudgetedScratch<'_, u32>; 8], [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
        [crate::PublishedRegionEdge<'_>; 16], [crate::RegionPoint<'_>; 12],
        [cosmos_numeric::RationalRef<'_, '_>; 24], [usize; 128], [CancellationToken<'_>; 16],
    )>() as u64
}
