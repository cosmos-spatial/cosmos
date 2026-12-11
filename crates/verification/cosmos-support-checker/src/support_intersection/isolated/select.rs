use super::payload::{FrozenContacts, freeze};
use crate::{
    SupportPoint, complete_events::slots, encode::Writer,
    error::{observe, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CompleteEventMerge, EventMerge};
use cosmos_runtime::ResourceLedger;

/// @brief 由候选的点来源选出双侧接触，再剔除共同开边端点。
/// @pre 原始来源按 A 后 B 的规范边顺序建立，split 为 A 的规范边数。
/// @post 输出冻结的候选点目录，保持事件顺序。点来源未认证，Checker 独立从已核边重建集合。
/// @complexity V 个点、E 条原子边、J 条来源、W 个输出幅值字，O(V+E+J+W) 时间、
/// O(V) 布尔暂存和 O(V+W) 输出字。
pub(super) fn collect<'l>(
    complete: &CompleteEventMerge<'_, '_, '_, '_, '_>,
    split: usize,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<FrozenContacts<'l>> {
    let events = complete.events();
    let mut selected = slots(ledger, events.point_count(), cancel)?;
    select(events, split, selected.as_mut_slice(), cancel)?;
    let mut count = 0;
    for &keep in selected.as_slice() {
        observe(cancel)?;
        count += usize::from(keep);
    }
    let selected = selected.as_slice();
    let words = encode(events, selected, Writer::point_rows(count, None, cancel), cancel)?;
    freeze(count, words, ledger, cancel, |output| {
        let writer = Writer::point_rows(count, Some(output), cancel);
        require(encode(events, selected, writer, cancel)? == words)
    })
}

fn select(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    split: usize,
    selected: &mut [bool],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut remaining = events.point_source_count();
    for (point, keep) in selected.iter_mut().enumerate() {
        observe(cancel)?;
        let mut sides = [false; 2];
        let mut sources = events.point_sources(point).ok_or_else(rejected)?;
        while let Some((source, _)) = sources.checked_next()? {
            observe(cancel)?;
            remaining = remaining.checked_sub(1).ok_or_else(rejected)?;
            require(source < events.source_count())?;
            sides[usize::from(source >= split)] = true;
        }
        *keep = sides == [true; 2];
    }
    require(remaining == 0)?;

    // 两侧必须同覆一条开边，分属两条入射开边的两侧覆盖仍可能形成孤点。
    let mut remaining = events.edge_source_count();
    for edge in 0..events.edge_count() {
        observe(cancel)?;
        let mut sides = [false; 2];
        let mut sources = events.edge_sources(edge).ok_or_else(rejected)?;
        while let Some((source, _)) = sources.checked_next()? {
            observe(cancel)?;
            remaining = remaining.checked_sub(1).ok_or_else(rejected)?;
            sides[usize::from(source >= split)] = true;
        }
        if sides == [true; 2] {
            for point in events.edge(edge).ok_or_else(rejected)?.endpoints() {
                *selected.get_mut(point).ok_or_else(rejected)? = false;
            }
        }
    }
    require(remaining == 0)
}

fn encode(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    selected: &[bool],
    mut writer: Writer<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut row = 0;
    for (i, &keep) in selected.iter().enumerate() {
        observe(cancel)?;
        if keep {
            let point = events.point(i).ok_or_else(rejected)?;
            writer.mark(row)?;
            writer.point(SupportPoint::from_intersection(&point))?;
            row += 1;
        }
    }
    writer.finish()
}
