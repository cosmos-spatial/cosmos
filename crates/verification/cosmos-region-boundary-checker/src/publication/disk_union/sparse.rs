use super::{
    super::{PreparedRegion, encode::Writer, payload::Payload, shape::Shape},
    directory::Directory, draft::Draft, geometry::{Dyadic, carrier}, matching::Matching,
    number::{Numbers, WidePoint, write_rat}, verify,
};
use crate::{Disk, error::{cancel_at, capacity_error, observe, require}};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// @brief 统一发布全部简单连通的互离闭盘组，保持一份共同的无界外部。
/// @pre 匹配已经基于全部真实输入闭盒及圆盘关系核验。
/// @post 实际冻结载荷逐条绑定原始圆及规范拓扑。所有暂存在返回本次准备结果前归还。
/// @complexity G 个组，K 个穿越组，O(G log(G+1)) 次排序比较，K 次精确圆交。
/// 载荷、记录和索引数均为 O(G)，仅为真穿越保存多字交点。
pub(super) fn prepare<'l>(
    input: &[Disk], matching: &Matching<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let walks = matching.groups().len();
    let items = walks.checked_mul(2).ok_or_else(capacity_error)?;
    let components = walks.checked_add(1).ok_or_else(capacity_error)?;
    let shape = Shape::from_counts(items, items, walks, components)?;
    let draft = Draft::new(input, matching, ledger, cancel)?;
    let mut numbers = Numbers::new(ledger, cancel)?;
    let directory = Directory::new(&draft, walks, items, &mut numbers, ledger, cancel)?;
    let words = write(&draft, &directory, shape, None, cancel)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel)?;
        let output = loan.as_mut_slice();
        require(write(&draft, &directory, shape, Some(output), cancel)? == words)?;
        before_freeze(output);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    drop(draft);
    let data = Payload { shape, words: frozen.as_slice() };
    verify::check(&data, input, matching, &directory, &mut numbers, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { words, shape })
}

fn write(
    draft: &Draft<'_, '_>, directory: &Directory<'_>, shape: Shape, output: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, shape.records, cancel);
    for &vertex in directory.points.sources() {
        writer.begin_record()?;
        draft.point(vertex)?.write(&mut writer)?;
    }
    for &edge in directory.edges.sources() {
        writer.begin_record()?;
        let walk = directory.walks.number(edge / 2)?;
        let successor = directory.edges.number(edge ^ 1)?;
        let [start, end] = [directory.points.number(edge)?, directory.points.number(edge ^ 1)?];
        for value in [start, end, walk, successor, walk + 1, 0, 2] {
            writer.word(value)?;
        }
        for value in carrier(draft.carrier(edge)?).each_ref().map(Dyadic::limbs) {
            write_rat(&mut writer, value)?;
        }
    }
    for (walk, &group) in directory.walks.sources().iter().enumerate() {
        writer.begin_record()?;
        let [a, b] = [directory.edges.number(2 * group)?, directory.edges.number(2 * group + 1)?];
        for value in [walk + 1, 2, a.min(b), a.max(b)] {
            writer.word(value)?;
        }
    }
    writer.begin_record()?;
    writer.word(0)?;
    writer.word(shape.edges)?;
    for edge in 0..shape.edges {
        observe(cancel)?;
        writer.word(edge)?;
    }
    for walk in 0..shape.walks {
        writer.begin_record()?;
        for value in [1, 1, walk] {
            writer.word(value)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}

pub(super) fn control_bytes() -> Result<u64> {
    let local = size_of::<(
        [Draft<'_, '_>; 4], [Directory<'_>; 4], [Matching<'_>; 4],
        [WidePoint; 10], [Numbers<'_, '_>; 4], [Payload<'_>; 4], [Writer<'_, '_>; 5],
        [cosmos_intersection::CircleCrossingCapacity; 3], [cosmos_intersection::CandidatePoints<'_>; 4],
        [BudgetedScratch<'_, usize>; 18], [BudgetedBuffer<'_, u32, Building>; 3],
        [BudgetedBuffer<'_, u32, Frozen>; 3], [cosmos_runtime::PreparedResult<'_, u32>; 4],
        [crate::disk_contacts::order::Orders<'_>; 3], [Shape; 5], [BufferLayout<u32>; 8],
        [CancellationToken<'_>; 18], [Disk; 20], [Dyadic; 24], [usize; 128],
        [crate::RegionPoint<'_>; 16], [crate::PublishedRegionEdge<'_>; 10],
        [cosmos_numeric::RationalRef<'_, '_>; 30], [cosmos_numeric::QuadraticRef<'_, '_, '_>; 16],
    )>() as u64;
    [local, super::super::empty_region_control_bytes()?,
        cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
