//! 有序混合链报告。沿成品方向读取共段原边和两侧开面，保持二者独立。
use super::{
    GridScalar, Object, Scalar,
    round_trace::{curve_scalar, fields, indices, packed_row},
};
use crate::{abi::Handle, status::{HANDLE, INTERNAL, RANGE, Result}};
use cosmos_api::{MixedRegionChainTrace, RegionBooleanOperation, RegionChainSide};

pub(super) const TABLE: u32 = 19;

#[repr(C)]
struct Side {
    depth: u32,
    has_write: u32,
    input: u32,
    operation: u32,
    inverted: u32,
}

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
    left: Side,
    right: Side,
}

#[repr(C)]
pub(crate) struct Source {
    input: u32,
    operation: u32,
    edge: u32,
    reversed: u32,
}

fn trace(object: &Object) -> Result<&MixedRegionChainTrace> {
    let Object::MixedChainTrace(value) = object else { return Err(HANDLE); };
    Ok(value)
}

// 冻结目录的编码只在内核内解释，C 的四个操作码从 0 起，与指令表一致。
fn opcode(op: RegionBooleanOperation) -> u32 {
    match op {
        RegionBooleanOperation::Union => 0,
        RegionBooleanOperation::Intersection => 1,
        RegionBooleanOperation::Difference => 2,
        RegionBooleanOperation::SymmetricDifference => 3,
    }
}

/// 位置零是合法的种子赋值，不能用它指示本侧没有赋值。
fn side(value: RegionChainSide) -> Side {
    let (input, operation) = value.last_write.map_or((0, 0), |w| (w.input, opcode(w.operation)));
    Side {
        depth: value.depth, has_write: u32::from(value.last_write.is_some()),
        input, operation, inverted: u32::from(value.inverted),
    }
}

/// 只读一条真实正长子片。两侧各自的最后一次强制赋值可来自不共边的输入。
/// 常数次定位及精确视图解码，不分配。标量仅在该报告存活期内有效。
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
        kind, reserved: 0, left: side(row.left), right: side(row.right),
    })
}

/// 只按本行的原序位置读一项，边号属于该输入的规范边界，反向以成品方向为准。
pub(crate) fn source(object: &Object, piece: u64, index: u64, position: u64) -> Result<Source> {
    let trace = trace(object)?;
    let (p, i) = indices(piece, index)?;
    let row = trace.span(p as usize, i as usize).ok_or(RANGE)?;
    let position = usize::try_from(position).map_err(|_| RANGE)?;
    let item = row.source(position).ok_or(RANGE)?;
    Ok(Source {
        input: item.input, operation: opcode(item.operation), edge: item.edge, reversed: u32::from(item.reversed),
    })
}

/// 表号由上层分派。每次重借重新核对报告类型、两个下标和字段。
pub(super) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let p = (loc.row >> 32) as usize;
    let i = (loc.row & u64::from(u32::MAX)) as usize;
    let row = trace(object)?.span(p, i).ok_or(RANGE)?;
    curve_scalar(row.geometry, loc.field)
}
