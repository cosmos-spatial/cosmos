use super::{CheckedEventEmbedding, Payload, event_carrier, order, read_event_point};
use crate::{
    SupportCarrier, complete_events::slots, error::{observe, rejected, require},
    payload::{read_edge_row, read_piece_row, read_point_row},
    support_intersection::{verify_copied_point, verify_copied_rational},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;

/// @brief 从已检嵌入及运算的权威选择独立逐项比对真实冻结载荷。
/// @pre 权威谓词只读取与本次运算绑定的已检输入。当前载荷可能遗漏或损坏任意编码字段。
/// @post 点号是实际所选边两端在事件精确点序中的密排号。每条所选边恰一条，
/// 端点度为 1，来源指实际所选开边在事件扫描中的次序，子区间、载体、坐标完整绑定。
/// @complexity O(V+E+J+W) 遍历、相邻共弧的精确圆键比较及 O(V+M) 槽，M 为共边数。
pub(super) fn verify(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, carrier_bits: u64, data: Payload<'_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    expected: impl Fn(usize) -> Result<bool>,
) -> Result<()> {
    let events = checked.events();
    let shape = data.shape;
    require(shape.edges.checked_mul(2) == Some(shape.points)
        && shape.edges.checked_mul(6) == Some(shape.directory)
        && [shape.contours, shape.sources, shape.pieces, shape.claims].iter().all(|&n| n == shape.edges))?;
    let mut by_source = slots::<Option<usize>>(ledger, shape.sources, cancel)?;
    let first_arc = verify_layout(data, by_source.as_mut_slice(), cancel)?;
    let mut arc_order = slots::<usize>(ledger, shape.edges - first_arc, cancel)?;
    let mut ranks = slots::<Option<usize>>(ledger, if shape.points == 0 { 0 } else { events.point_count() }, cancel)?;
    let mut next_source = 0;
    for id in 0..events.edge_count() {
        observe(cancel)?;
        if !expected(id)? { continue; }
        let index = by_source.as_slice().get(next_source).and_then(|&index| index).ok_or_else(rejected)?;
        let atom = events.edge(id).ok_or_else(rejected)?;
        let actual = data.edge(index)?;
        let piece = data.piece(index)?;
        let (actual_terms, expected_terms) = match (actual.carrier, event_carrier(events, atom.carrier_source())?) {
            (SupportCarrier::Line { a, b, c }, SupportCarrier::Line { a: x, b: y, c: z }) => ([a, b, c], [x, y, z]),
            (SupportCarrier::Circle { h, k, radius_squared }, SupportCarrier::Circle { h: x, k: y, radius_squared: z }) => {
                let offset = index.checked_sub(first_arc).ok_or_else(rejected)?;
                *arc_order.as_mut_slice().get_mut(offset).ok_or_else(rejected)? = id;
                ([h, k, radius_squared], [x, y, z])
            }
            _ => return Err(rejected()),
        };
        for (actual, expected) in actual_terms.into_iter().zip(expected_terms) {
            verify_copied_rational(actual, expected, cancel)?;
        }
        for ((event, actual), piece) in atom.endpoints().into_iter().zip(actual.endpoints).zip(piece.endpoints) {
            let rank = ranks.as_mut_slice().get_mut(event).ok_or_else(rejected)?;
            require(rank.replace(actual).is_none())?;
            let expected = read_event_point(events, event)?;
            verify_copied_point(data.point(actual)?, expected, cancel)?;
            verify_copied_point(piece, expected, cancel)?;
        }
        next_source += 1;
    }
    require(next_source == shape.sources)?;
    let mut next_rank = 0;
    for rank in ranks.as_slice() {
        observe(cancel)?;
        if let Some(rank) = *rank {
            require(rank == next_rank)?;
            next_rank += 1;
        }
    }
    require(next_rank == shape.points)?;
    order::verify_arcs(events, arc_order.as_slice(), carrier_bits, ledger, cancel)
}

/// 目录顺序与字节实际写入顺序有别。每点一行，随后每边交错写边和子区间，不能有间隙。
fn verify_layout(data: Payload<'_>, by_source: &mut [Option<usize>], cancel: CancellationToken<'_>) -> Result<usize> {
    let shape = data.shape;
    if shape.edges == 0 {
        require(data.words.is_empty())?;
        return Ok(0);
    }
    require(data.words.get(shape.contours * 2).copied().map(|x| x as usize) == Some(shape.directory))?;
    for i in 0..shape.points {
        observe(cancel)?;
        read_point_row(record(data, i, Some(i + 1))?)?;
    }
    let mut previous_start = None;
    let mut first_arc = None;
    for index in 0..shape.edges {
        observe(cancel)?;
        require(data.contour(index)? == (index, false))?;
        let edge_id = shape.points + index;
        let piece_id = shape.points + shape.edges + index;
        let edge = read_edge_row(record(data, edge_id, Some(piece_id))?)?;
        let [start, end] = edge.endpoints;
        require(start != end && start < shape.points && end < shape.points && edge.first_piece == index && edge.piece_count == 1)?;
        match edge.carrier {
            SupportCarrier::Line { .. } => {
                require(first_arc.is_none() && start < end && previous_start.is_none_or(|last| last < start))?;
                previous_start = Some(start);
            }
            SupportCarrier::Circle { .. } => { first_arc.get_or_insert(index); }
        }
        let piece = read_piece_row(record(data, piece_id, (index + 1 < shape.edges).then_some(edge_id + 1))?)?;
        let &[source, 0] = piece.claims else { return Err(rejected()); };
        let owner = by_source.get_mut(source as usize).ok_or_else(rejected)?;
        require(owner.replace(index).is_none())?;
    }
    Ok(first_arc.unwrap_or(shape.edges))
}

fn record(data: Payload<'_>, index: usize, next: Option<usize>) -> Result<&[u32]> {
    let start = data.shape.contours * 2;
    let offsets = data.words.get(start..data.shape.directory).ok_or_else(rejected)?;
    let offset = |index| offsets.get(index).copied().map(|value: u32| value as usize).ok_or_else(rejected);
    let lo = offset(index)?;
    let hi = match next { Some(next) => offset(next)?, None => data.words.len() };
    require(lo >= data.shape.directory && lo < hi)?;
    data.words.get(lo..hi).ok_or_else(rejected)
}
