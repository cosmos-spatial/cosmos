//! 两种读取方式都沿同一份已核来源声明查找，原线集只参与制表和核验。
use super::*;

pub(super) fn len(sources: usize, words: &Option<SharedBuffer<u64>>) -> usize {
    words.as_ref().map_or(0, |w| w.as_slice()[sources] as usize)
}

pub(super) fn source_range(
    sources: usize, words: &Option<SharedBuffer<u64>>, id: usize,
) -> Option<Range<usize>> {
    if id >= sources { return None; }
    let w = words.as_ref()?.as_slice();
    Some(w[id] as usize..w[id + 1] as usize)
}

/// 按声明块起点二分定位，不按重复次数物化。有向行号不能截断到规范行表的位宽。
/// 只借用同次已核表。逆向时同步翻转段序、行进端、弧向和共边材料侧。
pub(super) fn get<'a>(
    sources: usize, edges: usize, curves: &'a PublishedErosionCurves,
    tables: &'a Option<[SharedBuffer<u32>; 3]>, words: &Option<SharedBuffer<u64>>, contours: usize, i: usize,
) -> Option<WireSourceVisit<'a>> {
    if i >= len(sources, words) { return None; }
    let words = words.as_ref()?.as_slice();
    let end = words.len().checked_sub(contours.checked_mul(2)?)?;
    let blocks = words.get(sources.checked_add(1)?..end)?;
    let mut lo = 0;
    let mut hi = blocks.len() / 4;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if blocks[4 * mid] as usize <= i { lo = mid + 1; } else { hi = mid; }
    }
    let base = lo.checked_sub(1)?.checked_mul(4)?;
    let &[start, source, flat, rev, ..] = blocks.get(base..)? else { return None; };
    let (directory, table, labels) = read_tables(edges, curves.len(), tables.as_ref()?)?;
    let range = table.range(flat as usize)?;
    let offset = i.checked_sub(start as usize)?;
    if offset >= range.len() { return None; }
    let row = if rev == 0 { range.start + offset } else { range.end - 1 - offset };
    let (part, subinterval) = decode_part(curves, directory, &table, labels, row)?;
    let (mut curve, mut endpoints) = (part.span.curve, part.endpoints);
    let direction = if rev == 0 {
        SourceDirection::Forward
    } else {
        endpoints.swap(0, 1);
        match &mut curve {
            AlgebraicBoundaryPieceView::Segment(seg) => seg.endpoints.swap(0, 1),
            AlgebraicBoundaryPieceView::Arc(arc) => {
                arc.endpoints.swap(0, 1);
                arc.direction = match arc.direction {
                    ArcDirection::Clockwise => ArcDirection::Counterclockwise,
                    ArcDirection::Counterclockwise => ArcDirection::Clockwise,
                };
            }
            // 这里的曲段来自已核的解析余曲表。
            AlgebraicBoundaryPieceView::Compact(_) => return None,
        }
        SourceDirection::Reverse
    };
    let boundary = part.span.boundary.map(|h| WireVisitBoundary {
        piece: h.piece, material_on_left: h.same_direction != (rev != 0),
    });
    Some(WireSourceVisit {
        source: source as usize, row, wire_edge: part.span.wire_edge, subinterval,
        direction, curve, location: part.location, endpoints, boundary,
    })
}
