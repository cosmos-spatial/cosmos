use super::super::slots;
use crate::{PublishedRegion, PublishedRegionGeometry, error::{observe, rejected, require}, publication::{payload::Payload, window::source::{algebraic_eq, rational_eq}}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Hole, Interior}, cross_profile::{BoundaryEdge, Curve, Vertex}};
use cosmos_runtime::ResourceLedger;
use cosmos_intersection::ArcDirection::Clockwise;

#[derive(Default)]
struct Incidence {
    point: Option<Vertex>,
    flags: u8,
}

/// 逐边核对冻结的几何和目录边键，独立复核一入一出、后继、游走和各分量成员。
pub(super) fn verify(
    inputs: [&PublishedRegion; 2], geometry: &[BoundaryEdge],
    data: &Payload<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    data.verify_directory()?;
    require(geometry.len() == data.shape.edges && data.shape.points == data.shape.edges)?;
    let mut points = slots::<Incidence>(ledger, data.shape.points, cancel)?;
    let mut previous_key = None;
    for (id, &expected) in geometry.iter().enumerate() {
        observe(cancel)?;
        let key = expected.key();
        require(previous_key.is_none_or(|prev| prev < key))?;
        previous_key = Some(key);
        let actual = data.edge(id)?;
        require(actual.endpoints[0] != actual.endpoints[1] && matches_curve(actual.geometry, expected.curve, expected.clockwise))?;
        let [input, edge] = expected.source.ok_or_else(rejected)?;
        let source = inputs.get(input).and_then(|r| r.edge(edge)).ok_or_else(rejected)?;
        require(matches_curve(source.geometry, expected.curve, expected.clockwise))?;
        for (side, (p, vertex)) in actual.endpoints.into_iter().zip(expected.vertices).enumerate() {
            let row = points.as_mut_slice().get_mut(p).ok_or_else(rejected)?;
            let mask = 1 << side;
            require(row.flags & mask == 0 && row.point.is_none_or(|prev| prev == vertex))?;
            let actual = data.point(p)?;
            let coordinates = vertex.coordinates().ok_or_else(rejected)?;
            require(actual.0.into_iter().zip(coordinates).all(|(v, expected)| algebraic_eq(v, expected.center, expected.radical)))?;
            row.flags |= mask;
            row.point = Some(vertex);
        }
        let next = data.edge(actual.successor)?;
        require(actual.endpoints[1] == next.endpoints[0] && actual.walk == next.walk
            && actual.left_component == next.left_component && actual.right_component == next.right_component)?;
        let next_geometry = geometry.get(actual.successor).ok_or_else(rejected)?;
        if expected.curve == next_geometry.curve && expected.clockwise == next_geometry.clockwise {
            let walk = data.walk(actual.walk)?;
            require(walk.edge_count() == 2 && matches!(expected.curve, Curve::Circle(_))
                && expected.vertices.iter().all(|p| p.side == 0))?;
        }
    }
    let mut previous = None;
    for row in points.as_slice() {
        observe(cancel)?;
        let point = row.point.ok_or_else(rejected)?;
        require(row.flags == 3 && previous.is_none_or(|prev| prev < point))?;
        previous = Some(point);
    }
    verify_walks(data, ledger, cancel)?;
    verify_members(data, ledger, cancel)
}

fn matches_curve(actual: PublishedRegionGeometry<'_>, expected: Curve, clockwise: bool) -> bool {
    match (actual, expected) {
        (PublishedRegionGeometry::Segment { a, b, c }, Curve::Line(values)) => [a, b, c].into_iter().zip(values).all(|(a,b)| rational_eq(a, b)),
        (PublishedRegionGeometry::Arc { h, k, radius_squared, direction }, Curve::Circle(values)) =>
            matches!(direction, Clockwise) == clockwise && [h, k, radius_squared].into_iter().zip(values).all(|(a,b)| rational_eq(a, b)),
        _ => false,
    }
}

fn verify_walks(data: &Payload<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let mut seen = slots::<u8>(ledger, data.shape.edges, cancel)?;
    let mut previous = None;
    for id in 0..data.shape.walks {
        observe(cancel)?;
        let walk = data.walk(id)?;
        let first = walk.edge(0).ok_or_else(rejected)?;
        require(previous.is_none_or(|prev| prev < first))?;
        previous = Some(first);
        let mut next = first;
        for edge in walk.edges() {
            observe(cancel)?;
            require(edge >= first && edge == next)?;
            let seen = seen.as_mut_slice().get_mut(edge).ok_or_else(rejected)?;
            require(*seen == 0)?;
            *seen = 1;
            let row = data.edge(edge)?;
            require(row.walk == id && row.left_component == walk.left_component)?;
            next = row.successor;
        }
        require(next == first)?;
    }
    for &flag in seen.as_slice() {
        observe(cancel)?;
        require(flag == 1)?;
    }
    Ok(())
}

fn verify_members(data: &Payload<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let mut edges = slots::<u8>(ledger, data.shape.edges, cancel)?;
    let mut walks = slots::<u8>(ledger, data.shape.walks, cancel)?;
    let (mut kind_order, mut first_member) = (0, None);
    for id in 0..data.shape.components {
        observe(cancel)?;
        let component = data.component(id)?;
        let current = match component.kind { Exterior => 0, Interior => 1, Hole => 2 };
        require((id == 0) == (current == 0) && kind_order <= current)?;
        if current != 0 {
            let first = component.member(0).ok_or_else(rejected)?;
            require(kind_order != current || first_member.is_none_or(|prev| prev < first))?;
            first_member = Some(first);
        }
        kind_order = current;
        let mut previous = None;
        for member in component.members() {
            observe(cancel)?;
            require(previous.is_none_or(|prev| prev < member))?;
            previous = Some(member);
            let flags = if current == 1 {
                require(data.walk(member)?.left_component == id)?;
                walks.as_mut_slice()
            } else {
                require(data.edge(member)?.right_component == id)?;
                edges.as_mut_slice()
            };
            let slot = flags.get_mut(member).ok_or_else(rejected)?;
            require(*slot == 0)?;
            *slot = 1;
        }
    }
    for &flag in walks.as_slice().iter().chain(edges.as_slice()) {
        observe(cancel)?;
        require(flag == 1)?;
    }
    Ok(())
}
