//! 混合区域覆盖报告。两侧层数来自开面，边来源只列当前位置的正长共段。
use super::{
    GridScalar, Object, Scalar,
    round_trace::{curve_scalar, fields, indices, packed_row},
};
use crate::{abi::Handle, status::{HANDLE, INTERNAL, RANGE, Result}};
use cosmos_api::RegionCoverageTrace;

pub(super) const TABLE: u32 = 20;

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
    left_depth: u32,
    right_depth: u32,
}

#[repr(C)]
pub(crate) struct Source {
    input: u32,
    edge: u32,
    reversed: u32,
}

fn trace(object: &Object) -> Result<&RegionCoverageTrace> {
    let Object::CoverageTrace(value) = object else { return Err(HANDLE); };
    Ok(value)
}

/// 读一条已核子片。穿过的材料可同时增加两侧层数而不贡献本段原边。
/// 拓扑编号属于规范片，精确端点与层数属于当前子片。只读至返回，标量随报告失效。
pub(crate) fn record(object: &Object, owner: Handle, piece: u64, index: u64) -> Result<Span> {
    let trace = trace(object)?;
    let (p, i) = indices(piece, index)?;
    let row = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let (walk, next) = trace.boundary_piece_topology(p as usize).ok_or(INTERNAL)?;
    let span_count = trace.span_count(p as usize).ok_or(INTERNAL)?;
    let source_count = row.source_count();
    let (coordinates, carrier, kind) = fields(owner, TABLE, packed_row(p, i), row.geometry)?;
    Ok(Span {
        coordinates, carrier, walk: walk as u64, next: next as u64,
        span_count: span_count as u64, source_count: source_count as u64,
        kind, reserved: 0, left_depth: row.left_depth, right_depth: row.right_depth,
    })
}

/// 只读一项原边，不合并重复位置。常数次目录定位，另计实际几何视图解码。
pub(crate) fn source(object: &Object, piece: u64, index: u64, position: u64) -> Result<Source> {
    let trace = trace(object)?;
    let (p, i) = indices(piece, index)?;
    let row = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let position = usize::try_from(position).map_err(|_| RANGE)?;
    let item = row.source(position).ok_or(RANGE)?;
    Ok(Source { input: item.input, edge: item.edge, reversed: u32::from(item.reversed) })
}

/// 已按表号分派。每次重借核对报告类型、片号、子片号及标量字段。
pub(super) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let p = (loc.row >> 32) as usize;
    let i = (loc.row & u64::from(u32::MAX)) as usize;
    let row = trace(object)?.span(p, i).ok_or(RANGE)?;
    curve_scalar(row.geometry, loc.field)
}
