//! 报告中的子片定位。双索引只在已核报告的片和子片目录内解释。
use super::{ARC_CCW, ARC_CW, GridScalar, Object, RANGE, Result, SEGMENT, Scalar};
use crate::{abi::Handle, status::{HANDLE, INTERNAL}};
use cosmos_api::{AlgebraicBoundaryPieceView as View, ArcDirection, RoundBooleanTrace, RoundBoundarySpan, RoundUnionTrace};

pub(super) const TABLE: u32 = 15;
pub(super) const BOOLEAN_TABLE: u32 = 16;

#[repr(C)]
pub(crate) struct Span {
    coordinates: [Scalar; 4],
    carrier: [Scalar; 3],
    walk: u64,
    next: u64,
    span_count: u64,
    source_count: u64,
    kind: u32,
    reserved: u32,
}

pub(crate) fn report(object: &Object) -> Result<&RoundUnionTrace> {
    let Object::RoundTrace(trace) = object else { return Err(HANDLE); };
    Ok(trace)
}

pub(super) fn indices(piece: u64, index: u64) -> Result<(u32, u32)> {
    Ok((u32::try_from(piece).map_err(|_| RANGE)?, u32::try_from(index).map_err(|_| RANGE)?))
}

/// 只读定位来源切片，借用不超过报告。每个编号独立检查，不能截断为合法位置。
pub(crate) fn sources(trace: &RoundUnionTrace, piece: u64, index: u64) -> Result<&[u32]> {
    let (p, i) = indices(piece, index)?;
    Ok(trace.span(p as usize, i as usize).ok_or(RANGE)?.sources)
}

/// 读取一行正长子片。walk 和 next 属于规范片，标量的双索引指向本子片。
/// O(1) 目录定位，另计真实标量的只读解码。无临时申请。
pub(crate) fn record(trace: &RoundUnionTrace, owner: Handle, piece: u64, index: u64) -> Result<Span> {
    let (p, i) = indices(piece, index)?;
    let RoundBoundarySpan { geometry, sources } = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let span_count = trace.span_count(p as usize).ok_or(INTERNAL)?;
    let (walk, next) = trace.boundary_piece_topology(p as usize).ok_or(INTERNAL)?;
    let (coordinates, carrier, kind) = fields(owner, TABLE, packed_row(p, i), geometry)?;
    Ok(Span {
        coordinates, carrier, walk: walk as u64, next: next as u64, span_count: span_count as u64,
        source_count: sources.len() as u64, kind, reserved: 0,
    })
}

#[repr(C)]
pub(crate) struct BooleanSpan {
    coordinates: [Scalar; 4],
    carrier: [Scalar; 3],
    walk: u64,
    next: u64,
    span_count: u64,
    left_count: u64,
    right_count: u64,
    kind: u32,
    reverse_mask: u32,
}

fn boolean_trace(object: &Object) -> Result<&RoundBooleanTrace> {
    let Object::RoundBooleanTrace(trace) = object else { return Err(HANDLE); };
    Ok(trace)
}

/// 两列独立以本批原号排序，空列允许空读。两侧身份不随差集或方向位交换。
pub(crate) fn boolean_sources(object: &Object, piece: u64, index: u64, side: u32) -> Result<&[u32]> {
    let trace = boolean_trace(object)?;
    let (p, i) = indices(piece, index)?;
    let span = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let column = match side {
        0 => span.left,
        1 => span.right,
        _ => return Err(crate::status::ARGUMENT),
    };
    Ok(column.map_or(&[], |c| c.sources))
}

/// 两侧的反向位独立于支撑走向。只有该批在开子片处有真实边界时才有方向。
/// 常数次定位，借用的精确位置以当前报告为所有者，移交和释放同时使其失效。
pub(crate) fn boolean_record(object: &Object, owner: Handle, piece: u64, index: u64) -> Result<BooleanSpan> {
    let trace = boolean_trace(object)?;
    let (p, i) = indices(piece, index)?;
    let span = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let span_count = trace.span_count(p as usize).ok_or(INTERNAL)?;
    let (walk, next) = trace.boundary_piece_topology(p as usize).ok_or(INTERNAL)?;
    let (coordinates, carrier, kind) = fields(owner, BOOLEAN_TABLE, packed_row(p, i), span.geometry)?;
    let [left_count, right_count] = [span.left, span.right].map(|c| c.map_or(0, |v| v.sources.len() as u64));
    let reverse_mask = u32::from(span.left.is_some_and(|v| v.reversed))
        | (u32::from(span.right.is_some_and(|v| v.reversed)) << 1);
    Ok(BooleanSpan {
        coordinates, carrier, walk: walk as u64, next: next as u64,
        span_count: span_count as u64, left_count, right_count, kind, reverse_mask,
    })
}

pub(super) fn packed_row(p: u32, i: u32) -> u64 {
    (u64::from(p) << 32) | u64::from(i)
}

pub(super) fn fields(
    owner: Handle, table: u32, row: u64, geometry: View<'_>,
) -> Result<([Scalar; 4], [Scalar; 3], u32)> {
    let kind = match geometry {
        View::Segment(_) => SEGMENT,
        View::Arc(arc) => match arc.direction {
            ArcDirection::Counterclockwise => ARC_CCW,
            ArcDirection::Clockwise => ARC_CW,
        },
        _ => return Err(INTERNAL),
    };
    let field = |field| Scalar { owner, row, table, field };
    Ok(([0, 1, 2, 3].map(field), [4, 5, 6].map(field), kind))
}

/// 每次重借都将报告类型和标量表绑定，再核验双索引与字段。
pub(super) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let piece = (loc.row >> 32) as usize;
    let index = (loc.row & u64::from(u32::MAX)) as usize;
    let geometry = match loc.table {
        TABLE => report(object)?.span(piece, index).ok_or(RANGE)?.geometry,
        BOOLEAN_TABLE => boolean_trace(object)?.span(piece, index).ok_or(RANGE)?.geometry,
        _ => return Err(HANDLE),
    };
    curve_scalar(geometry, loc.field)
}

pub(super) fn curve_scalar(geometry: View<'_>, field: u32) -> Result<GridScalar<'_>> {
    let (ends, carrier) = match geometry {
        View::Segment(s) => (s.endpoints, [s.normal[0], s.normal[1], s.offset]),
        View::Arc(a) => (a.endpoints, [a.center[0], a.center[1], a.radius_squared]),
        _ => return Err(INTERNAL),
    };
    let field = field as usize;
    let value = match field {
        0..=3 => ends[field / 2][field % 2],
        4..=6 => carrier[field - 4],
        _ => return Err(RANGE),
    };
    Ok(GridScalar::General(value))
}
