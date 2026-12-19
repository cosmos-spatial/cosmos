pub(crate) mod scalar;
pub(crate) mod coverage;
pub(crate) mod wire_visits;
pub(crate) mod mixed_chain;
pub(crate) mod round_trace;
pub(crate) mod round_contact;
mod offset;
pub(crate) use offset::{OffsetPair, offset_pair};

use crate::{
    abi::{ARC_CCW, ARC_CW, Handle, KIND_REGION, KIND_WIRE, SEGMENT},
    object::Object,
    status::{RANGE, Result, kernel},
};
use cosmos_api::{AlgebraicMetricExpression, ArcDirection, bridge::{self, GridScalar}};

pub(crate) const ABSENT: u64 = u64::MAX;
pub(crate) const ENDPOINT: u32 = 0;
pub(crate) const EDGE: u32 = 1;
pub(crate) const METRIC: u32 = 2;
pub(crate) const WIRE_SUBINTERVAL: u32 = 12;
const OFFSET_METRIC: u32 = 13;
pub(crate) const ORDINARY_METRIC: u32 = 14;

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct Scalar {
    pub owner: Handle,
    pub row: u64,
    pub table: u32,
    pub field: u32,
}

#[repr(C)]
pub(crate) struct Shape {
    pub kind: u32,
    pub dimension: i32,
    pub points: u64,
    pub edges: u64,
    pub walks: u64,
    pub components: u64,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Edge {
    pub coordinates: [Scalar; 4],
    pub carrier: [Scalar; 3],
    pub radius: Scalar,
    pub points: [u64; 2],
    pub walk: u64,
    pub next: u64,
    pub left: u64,
    pub right: u64,
    pub kind: u32,
    pub flags: u32,
}

#[repr(C)]
pub(crate) struct DistancePair {
    pub roots: [[u32; 2]; 5],
    pub nodes: u32,
    pub reserved: u32,
}

#[repr(C)]
pub(crate) struct DistanceNode {
    pub kind: u32,
    pub left: u32,
    pub right: u32,
    pub reserved: u32,
    pub coefficient: Scalar,
}

impl DistanceNode {
    /// 只统一节点的 ABI 编码。局部编号解释与有理定位由对应持有者提供。
    pub(crate) fn from_expression(value: AlgebraicMetricExpression<'_>, rational: Scalar) -> Self {
        let absent = u32::MAX;
        let (kind, left, right) = match value {
            AlgebraicMetricExpression::Rational(_) => (0, absent, absent),
            AlgebraicMetricExpression::Add(a, b) => (1, a, b),
            AlgebraicMetricExpression::Subtract(a, b) => (2, a, b),
            AlgebraicMetricExpression::Multiply(a, b) => (3, a, b),
            AlgebraicMetricExpression::Sqrt(a) => (4, a, absent),
        };
        let coefficient = if kind == 0 { rational } else { Scalar::default() };
        Self { kind, left, right, reserved: 0, coefficient }
    }
}

pub(crate) fn shape(object: &Object) -> Result<Shape> {
    let (kind, dimension, walks, components) = match object {
        Object::Point(_) => (1, 0, 0, 0),
        Object::PointSet(_) => (2, 0, 0, 0),
        Object::Wire(_) => (KIND_WIRE, 1, 0, 0),
        Object::Region(v) => (KIND_REGION, 2, v.walk_count(), v.component_count()),
        Object::AlgebraicRegion(v) => (5, 2, v.boundary_walk_count(), 0),
        Object::ContactCurves(_) => (8, 1, 0, 0),
        Object::IsolatedPoints(_) => (9, 0, 0, 0),
        Object::WireIsolatedPoints(_) => (10, 0, 0, 0),
        Object::ErosionCurves(_) => (11, 1, 0, 0),
        Object::ErosionPoints(_) => (12, 0, 0, 0),
        Object::Parts(parts) => {
            use crate::parts::Parts;
            let (kind, walks, components) = match parts {
                Parts::RegionIntersection(value) => {
                    let area = value.area();
                    (13, area.walk_count(), area.component_count())
                }
                Parts::AlgebraicIntersection(value) => (29, value.area().boundary_walk_count(), 0),
                Parts::WireIntersection(_) => (14, 0, 0),
                Parts::AlgebraicWireIntersection(_) => (36, 0, 0),
                Parts::Inset(value) => (15, value.area.boundary_walk_count(), 0),
            };
            let mut result = Shape {
                kind, dimension: -1, points: 0, edges: 0, walks: walks as u64, components: components as u64,
            };
            for (index, source) in parts.sources().into_iter().enumerate() {
                let Some(source) = source else { continue; };
                let [points, edges] = bridge::exact_counts(source).map_err(kernel)?;
                result.points += points as u64;
                result.edges += edges as u64;
                if result.dimension == -1 && (points != 0 || edges != 0) {
                    result.dimension = 2 - index as i32;
                }
            }
            return Ok(result);
        }
        Object::Distance(_) => return Ok(Shape { kind: 6, dimension: -1, points: 0, edges: 0, walks: 0, components: 0 }),
        Object::OffsetDistance(_) => return Ok(report_shape(26)),
        Object::OrdinaryDistance(_) => return Ok(report_shape(27)),
        Object::Grid(v) => return Ok(Shape {
            kind: 7, dimension: -1, points: v.point_count() as u64, edges: v.edge_count() as u64,
            walks: v.walk_count() as u64, components: v.component_count() as u64,
        }),
        Object::Nearest(_) => return Ok(report_shape(16)),
        Object::RoundTrace(v) => return Ok(Shape {
            kind: 28, dimension: if v.is_empty() { -1 } else { 2 },
            edges: v.boundary_piece_count() as u64, walks: v.boundary_walk_count() as u64,
            points: 0, components: 0,
        }),
        Object::RoundBooleanTrace(v) => return Ok(Shape {
            kind: 30, dimension: if v.is_empty() { -1 } else { 2 },
            edges: v.boundary_piece_count() as u64, walks: v.boundary_walk_count() as u64,
            points: 0, components: 0,
        }),
        Object::Locations(_) => return Ok(report_shape(34)),
        Object::RoundBoundary(_) => return Ok(report_shape(35)),
        Object::WireVisits(_) => return Ok(report_shape(37)),
        Object::CoverageTrace(v) => return Ok(Shape {
            kind: 33, dimension: if v.is_empty() { -1 } else { 2 },
            edges: v.boundary_piece_count() as u64, walks: v.boundary_walk_count() as u64,
            points: 0, components: 0,
        }),
        Object::MixedChainTrace(v) => return Ok(Shape {
            kind: 32, dimension: if v.is_empty() { -1 } else { 2 },
            edges: v.boundary_piece_count() as u64, walks: v.boundary_walk_count() as u64,
            points: 0, components: 0,
        }),
        Object::RoundIntersectionTrace(v) => return round_contact::shape(v),
        Object::Projection(_) => return Ok(report_shape(17)),
        Object::AlgebraicProjection(_) => return Ok(report_shape(38)),
        Object::Scene(_) => return Ok(report_shape(39)),
        Object::RegionMeasure(_) | Object::WireLength(_) => return Ok(report_shape(18)),
        Object::Network(v) => return Ok(Shape {
            kind: 19, dimension: if v.edge_count() == 0 { -1 } else { 1 },
            points: v.point_count() as u64, edges: v.edge_count() as u64, walks: 0, components: 0,
        }),
        Object::RegionParts(_) => return Ok(report_shape(20)),
        Object::DiskContacts(_) => return Ok(report_shape(21)),
        Object::RoundClearances(_) => return Ok(report_shape(22)),
        Object::Mesh(v) => return Ok(Shape {
            kind: 23, dimension: crate::ffi::advanced::mesh_dimension(v.dimension()),
            points: v.point_count() as u64, edges: v.edge_count() as u64, walks: 0, components: 0,
        }),
        Object::AlgebraicPoint(_) => (24, 0, 0, 0),
        Object::AlgebraicSegment(_) => return Ok(Shape {
            kind: 25, dimension: 1, points: 2, edges: 1, walks: 0, components: 0,
        }),
    };
    let [points, edges] = bridge::exact_counts(object.grid_source()?).map_err(kernel)?;
    let dimension = if points == 0 && edges == 0 { -1 } else { dimension };
    Ok(Shape { kind, dimension, points: points as u64, edges: edges as u64, walks: walks as u64, components: components as u64 })
}

fn report_shape(kind: u32) -> Shape {
    Shape { kind, dimension: -1, points: 0, edges: 0, walks: 0, components: 0 }
}

pub(crate) fn edge(object: &Object, owner: Handle, row: u64, outer: u64) -> Result<Edge> {
    let edge = exact_edge(object, row as usize)?;
    let field = |field| Scalar { owner, row, table: EDGE, field };
    let (walk, next) = edge.walk.map_or((ABSENT, ABSENT), |(walk, next)| (walk as u64, next as u64));
    let (left, right) = edge.side.map_or((ABSENT, ABSENT), |v| (v.left as u64, v.right as u64));
    let kind = match edge.arc {
        None => SEGMENT,
        Some((ArcDirection::Counterclockwise, _)) => ARC_CCW,
        Some((ArcDirection::Clockwise, _)) => ARC_CW,
    };
    let full = bridge::exact_circle(&edge, outer).map_err(kernel)?;
    let flags = u32::from(full) | (u32::from(edge.rhs) << 1) | (u32::from(edge.carrier_radius) << 2);
    Ok(Edge {
        coordinates: [0, 1, 2, 3].map(field),
        carrier: if edge.carrier.is_some() { [4, 5, 6].map(field) } else { [Scalar::default(); 3] },
        radius: if edge.arc.is_some() { field(7) } else { Scalar::default() },
        points: edge.point_ids.map_or([ABSENT; 2], |v| v.map(|v| v as u64)),
        walk, next, left, right, kind, flags,
    })
}

pub(crate) fn exact_point(object: &Object, index: usize) -> Result<[GridScalar<'_>; 2]> {
    match object {
        Object::Network(v) => Ok(v.point(index).ok_or(RANGE)?.0.map(|axis| GridScalar::Quadratic(axis.into()))),
        Object::AlgebraicSegment(v) => Ok(v.endpoints().get(index).ok_or(RANGE)?.coordinates().map(GridScalar::Compact)),
        _ => bridge::exact_point(object.grid_source()?, index).map_err(kernel),
    }
}

fn exact_edge(object: &Object, index: usize) -> Result<bridge::ExactEdge<'_>> {
    match object {
        Object::Network(v) => bridge::network_edge(v, index).map_err(kernel),
        _ => bridge::exact_edge(object.grid_source()?, index).map_err(kernel),
    }
}

pub(crate) fn scalar(object: &Object, loc: Scalar) -> Result<GridScalar<'_>> {
    let index = loc.row as usize;
    let field = loc.field as usize;
    match loc.table {
        ENDPOINT => {
            let coordinates = exact_point(object, index)?;
            coordinates.get(field).copied().ok_or(RANGE)
        }
        EDGE => {
            let edge = exact_edge(object, index)?;
            match field {
                0..=3 => Ok(edge.coordinates[field / 2][field % 2]),
                4..=6 => Ok(edge.carrier.ok_or(RANGE)?[field - 4]),
                7 => edge.arc.map(|(_, radius)| radius).ok_or(RANGE),
                _ => Err(RANGE),
            }
        }
        WIRE_SUBINTERVAL if field < 4 => {
            let edge = (loc.row >> 32) as usize;
            let item = loc.row as u32 as usize;
            let subinterval = match object {
                Object::Wire(v) => v.subinterval(edge, item),
                Object::Network(v) => v.subinterval(edge, item),
                _ => return Err(crate::status::HANDLE),
            }.ok_or(RANGE)?;
            Ok(GridScalar::Quadratic(subinterval.endpoints[field / 2].0[field % 2].into()))
        }
        METRIC if field == 0 => {
            let Object::Distance(value) = object else { return Err(crate::status::HANDLE); };
            let node = u32::try_from(loc.row).map_err(|_| RANGE)?;
            let Some(AlgebraicMetricExpression::Rational(value)) = value.squared_distance().expression(node) else {
                return Err(RANGE);
            };
            Ok(GridScalar::rational(scalar::algebraic(value)))
        }
        OFFSET_METRIC => offset::scalar(object, index, field),
        ORDINARY_METRIC if field == 0 => {
            let Object::OrdinaryDistance(value) = object else { return Err(crate::status::HANDLE); };
            let [x, y] = value.left();
            let [u, v] = value.right();
            [value.squared_distance(), x, y, u, v].get(index).copied().map(GridScalar::General).ok_or(RANGE)
        }
        coverage::TABLE => coverage::scalar(object, loc),
        wire_visits::TABLE => wire_visits::scalar(object, loc),
        mixed_chain::TABLE => mixed_chain::scalar(object, loc),
        round_trace::TABLE | round_trace::BOOLEAN_TABLE => round_trace::scalar(object, loc),
        round_contact::CURVE_TABLE | round_contact::POINT_TABLE => round_contact::scalar(object, loc),
        _ => crate::query::scalar(object, loc),
    }
}
