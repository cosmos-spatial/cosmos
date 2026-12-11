use super::PreparedSupport;
use crate::{
    CheckedEventEmbedding, SupportCarrier, SupportPoint,
    complete_events::slots, encode::Writer, error::{observe, overflow, rejected, require},
    payload::{Payload, Shape},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalCarrier, EventMerge, PrimitiveFragment};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

mod cost;
mod order;
mod verify;
#[cfg(test)]
mod tests;

pub(crate) use cost::disjoint_curve_control_bytes;

#[derive(Clone, Copy, Default)]
struct Vertex {
    // 只在已选子图入射，密排点号在完整事件的精确点序上赋值。
    rank: Option<usize>,
    // 仅该边的低端保存原事件边号和按原扫描顺序产生的派生来源号。
    start: Option<[usize; 2]>,
    arc: bool,
}

/// @brief 直接冻结普通交的互不接续直段和解析弧。
/// @pre 已检事件绑定两侧规范边按角色排成的开放单片段轮廓。`split` 是第一侧轮廓数。
/// `carrier_bits` 为实际输入载体有理分量位长上界。
/// @post 如果各端只入射一条共同开边，已有嵌入已排除遗漏的共点和
/// 待合并区间，原子本身就是规范边。结果保留解析精确端点，每条边带一个开放派生来源。
/// 共同端点和完整圆周走通用规范化。资源、取消或冻结核验失败直接传出。
/// @complexity V 为全事件点数、E 为全事件边数、J 为边来源数、M 为共边数、W 为载荷字数。
/// 直段额外 O(V+E+J+W) 时间，圆弧排序增加 O(A log(A+1)) 次受控精确键比较，A 为
/// 共弧数。额外 O(V+M) 槽和比较幅值。已检嵌入前置成本由调用方承担。
/// @thread_safety 两个阶段各有独占计量的暂存，返回的冻结载荷仍归同次账目。
pub(crate) fn prepare_disjoint_common_curves<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, split: usize, carrier_bits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PreparedSupport<'l>>> {
    prepare(checked, split, carrier_bits, ledger, cancel, |_| Ok(()))
}

fn prepare<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, split: usize, carrier_bits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<Option<PreparedSupport<'l>>> {
    let events = checked.events();
    require(split <= events.source_count() && events.source_count() == events.original_contours().len())?;
    let selected = |index| {
        let mut masks = [false; 2];
        for (id, _) in events.edge_sources(index).ok_or_else(rejected)? {
            observe(cancel)?;
            masks[usize::from(id >= split)] = true;
        }
        Ok(masks == [true, true])
    };
    let expected = |index| {
        let mut left = false;
        let mut right = false;
        for (id, _) in events.edge_sources(index).ok_or_else(rejected)? {
            observe(cancel)?;
            if events.source(id).ok_or_else(rejected)?.contour() < split { left = true; } else { right = true; }
        }
        Ok(left && right)
    };
    prepare_selected(checked, carrier_bits, ledger, cancel, selected, expected, before_freeze)
}

/// 共用冻结器。资格判断消费实际选择，读取实际冻结载荷时对每条原子边独立询问权威谓词。
/// 两个谓词仅由本 crate 中相应的具名运算提供。
pub(crate) fn prepare_selected<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, carrier_bits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    selected: impl Fn(usize) -> Result<bool>, expected: impl Fn(usize) -> Result<bool>,
    before_freeze: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<Option<PreparedSupport<'l>>> {
    let events = checked.events();
    let Some((vertices, shape, arc_count)) = qualify(events, ledger, cancel, selected)? else { return Ok(None); };
    let arcs = order::sort_arcs(events, vertices.as_slice(), arc_count, carrier_bits, ledger, cancel)?;
    let words = encode(events, vertices.as_slice(), arcs.as_slice(), shape, None, cancel)?;
    let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel)?;
        let output = loan.as_mut_slice();
        require(encode(events, vertices.as_slice(), arcs.as_slice(), shape, Some(output), cancel)? == words)?;
        before_freeze(output)?;
    }
    let frozen = owner.freeze(words).map_err(|(error, _owner)| error)?;
    drop(vertices);
    drop(arcs);
    verify::verify(checked, carrier_bits, Payload { shape, words: frozen.as_slice() }, ledger, cancel, expected)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(Some(PreparedSupport { words, shape }))
}

fn qualify<'l>(
    events: &EventMerge<'_, '_, '_, '_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    selected: impl Fn(usize) -> Result<bool>,
) -> Result<Option<(BudgetedScratch<'l, Vertex>, Shape, usize)>> {
    let mut vertices = None;
    let mut count = 0usize;
    let mut arcs = 0usize;
    for index in 0..events.edge_count() {
        observe(cancel)?;
        if !selected(index)? { continue; }
        let edge = events.edge(index).ok_or_else(rejected)?;
        let arc = matches!(events.source_fragment(edge.carrier_source()).ok_or_else(rejected)?, PrimitiveFragment::Arc { .. });
        if vertices.is_none() {
            vertices = Some(slots::<Vertex>(ledger, events.point_count(), cancel)?);
        }
        let rows = vertices.as_mut().ok_or_else(rejected)?.as_mut_slice();
        let [start, end] = edge.endpoints();
        require(start != end && start < rows.len() && end < rows.len() && (arc || start < end))?;
        if rows[start].rank.is_some() || rows[end].rank.is_some() { return Ok(None); }
        rows[start] = Vertex { rank: Some(0), start: Some([index, count]), arc };
        rows[end].rank = Some(0);
        count = count.checked_add(1).ok_or_else(overflow)?;
        arcs += usize::from(arc);
    }
    let mut vertices = match vertices {
        Some(rows) => rows,
        None => slots(ledger, 0, cancel)?,
    };
    let mut points = 0usize;
    for slot in vertices.as_mut_slice() {
        observe(cancel)?;
        if slot.rank.is_some() {
            slot.rank = Some(points);
            points += 1;
        }
    }
    let directory = count.checked_mul(6).ok_or_else(overflow)?;
    u32::try_from(directory).map_err(|_| overflow())?;
    require(points == count * 2)?;
    Ok(Some((vertices, Shape { contours: count, sources: count, points, edges: count, pieces: count, claims: count, directory }, arcs)))
}

fn encode(
    events: &EventMerge<'_, '_, '_, '_, '_>, rows: &[Vertex], arcs: &[[usize; 2]], shape: Shape,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::support_rows(shape, output, cancel);
    for source in 0..shape.sources {
        observe(cancel)?;
        writer.set(2 * source, source)?;
        writer.set(2 * source + 1, 0)?;
    }
    for (point, &Vertex { rank, .. }) in rows.iter().enumerate() {
        observe(cancel)?;
        if let Some(rank) = rank {
            writer.mark(rank)?;
            writer.point(read_event_point(events, point)?)?;
        }
    }
    let mut index = 0;
    let lines = rows.iter().map(|vertex| vertex.start.filter(|_| !vertex.arc));
    for candidate in lines.chain(arcs.iter().copied().map(Some)) {
        observe(cancel)?;
        let Some([edge, source]) = candidate else { continue; };
        let edge = events.edge(edge).ok_or_else(rejected)?;
        let [start, end] = edge.endpoints();
        writer.mark(shape.points + index)?;
        for value in [rows[start].rank.ok_or_else(rejected)?, rows[end].rank.ok_or_else(rejected)?, index, 1] {
            writer.word(value)?;
        }
        match event_carrier(events, edge.carrier_source())? {
            SupportCarrier::Line { a, b, c } => writer.carrier(0, [a, b, c])?,
            SupportCarrier::Circle { h, k, radius_squared } => writer.carrier(1, [h, k, radius_squared])?,
        }
        writer.mark(shape.points + shape.edges + index)?;
        writer.word(1)?;
        writer.point(read_event_point(events, start)?)?;
        writer.point(read_event_point(events, end)?)?;
        writer.word(source)?;
        writer.word(0)?;
        index += 1;
    }
    require(index == shape.edges)?;
    writer.finish()
}

fn read_event_point<'r>(events: &'r EventMerge<'_, '_, '_, '_, '_>, point: usize) -> Result<SupportPoint<'r>> {
    let point = events.point(point).ok_or_else(rejected)?;
    Ok(SupportPoint::from_intersection(&point))
}

fn event_carrier<'r>(events: &'r EventMerge<'_, '_, '_, '_, '_>, source: usize) -> Result<SupportCarrier<'r>> {
    Ok(SupportCarrier::from(CanonicalCarrier::from(events.source_fragment(source).ok_or_else(rejected)?)))
}
