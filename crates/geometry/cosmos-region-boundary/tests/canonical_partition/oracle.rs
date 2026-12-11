use crate::arrangement_components_fixture::TOKEN;
use cosmos_intersection::{
    ArcDirection, CanonicalCarrier, FragmentIntersectionPoint, SourceDirection, SupportPredicates,
};
use cosmos_numeric::{IntegerSign, RationalRef};
use cosmos_region_boundary::{
    ArrangementRegionBoundary, CanonicalRegionBoundary, CanonicalRegionBoundaryEdge,
    RegionBoundaryGeometry, RegionBoundaryPartitionStorage, partition_region_boundary,
    region_boundary_partition_capacity,
};

pub fn with_partition(
    boundary: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>,
    check: impl FnOnce(&CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>),
) {
    let layout = region_boundary_partition_capacity(boundary, TOKEN).unwrap();
    let mut output = vec![u64::MAX; layout.output_layout().capacity()];
    let part = {
        let mut indices = vec![u64::MAX; layout.indices_layout().capacity()];
        let mut workspace = vec![u32::MAX; layout.workspace_layout().capacity()];
        let result = partition_region_boundary(
            boundary,
            RegionBoundaryPartitionStorage {
                output: &mut output, indices: &mut indices, workspace: &mut workspace,
            },
            TOKEN,
        )
        .unwrap();
        indices.fill(u64::MAX);
        workspace.fill(u32::MAX);
        result
    };
    assert!(core::ptr::eq(part.source_boundary(), boundary));
    check(&part);
    assert_mapping(&part);
}

/// 从原游走独立重建有向子边序列，为每条规范边逐段检查精确载体、端点和两侧标签。
fn assert_mapping(part: &CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>) {
    let source = part.source_boundary();
    let skeleton = source.checked().material().faces().components();
    let events = skeleton.rotation().events();
    let cap = skeleton.rotation().arrangement_components_capacity().unwrap();
    let mut workspace = vec![0; cap.workspace_layout().capacity()];
    let mut predicates = SupportPredicates::new(&mut workspace, cap.comparison_capacity(), TOKEN).unwrap();
    assert_eq!(part.walk_count(), source.walk_count());
    assert_eq!(part.piece_count(), source.boundary_edge_count());
    let mut occurred = vec![false; part.point_count()];
    let mut piece_begin = 0;
    let mut edge_begin = 0;
    for w in 0..part.walk_count() {
        let walk = part.walk(w).unwrap();
        let source_walk = source.walk(w).unwrap();
        assert_eq!(walk.left_component, source_walk.left_component);
        assert_eq!(walk.edges.start, edge_begin);
        assert!(!walk.edges.is_empty());
        let first = part.edge(walk.edges.start).unwrap();
        let first_source = part.source_edge(first.pieces.start).unwrap();
        assert!(source_walk.edges.contains(&first_source));
        let traversal = (first_source..source_walk.edges.end).chain(source_walk.edges.start..first_source);
        let mut actual = Vec::new();
        let mut vertex = first.endpoints[0];
        for edge in walk.edges.clone() {
            let edge = part.edge(edge).unwrap();
            assert_eq!(edge.endpoints[0], vertex);
            assert_ne!(edge.endpoints[0], edge.endpoints[1]);
            assert_eq!(edge.left_component, walk.left_component);
            occurred[vertex] = true;
            vertex = edge.endpoints[1];
            let from = part.source_vertex(edge.endpoints[0]).unwrap();
            let to = part.source_vertex(edge.endpoints[1]).unwrap();
            let mut endpoint = from;
            assert_eq!(edge.pieces.start, piece_begin);
            assert!(!edge.pieces.is_empty());
            for i in edge.pieces.clone() {
                let source_id = part.source_edge(i).unwrap();
                actual.push(source_id);
                let original = source.boundary_edge(source_id).unwrap();
                assert_eq!(original.endpoints[0], endpoint);
                assert_eq!(original.left_component, edge.left_component);
                assert_eq!(original.right_component, edge.right_component);
                let half = skeleton.half_edge(original.half_edge).unwrap();
                let carrier = events.edge(half.atom).unwrap().carrier_source();
                let original = events.source_fragment(carrier).unwrap().into();
                let expected = match edge.geometry {
                    RegionBoundaryGeometry::Segment(line) => CanonicalCarrier::Line(line),
                    RegionBoundaryGeometry::Arc { circle, direction } => {
                        let expected = match direction {
                            ArcDirection::Counterclockwise => SourceDirection::Forward,
                            ArcDirection::Clockwise => SourceDirection::Reverse,
                        };
                        assert_eq!(half.direction, expected);
                        CanonicalCarrier::Circle(circle)
                    }
                };
                assert_eq!(predicates.carriers(expected, original).unwrap(), core::cmp::Ordering::Equal);
                endpoint = half.endpoints[1];
            }
            assert_eq!(endpoint, to);
            piece_begin = edge.pieces.end;
        }
        assert_eq!(vertex, first.endpoints[0]);
        assert!(actual.into_iter().eq(traversal));
        edge_begin = walk.edges.end;
    }
    assert!(occurred.into_iter().all(|present| present));
    assert_eq!(piece_begin, part.piece_count());
    assert_eq!(edge_begin, part.edge_count());
    assert!(part.edge(part.edge_count()).is_none());
    assert!(part.point(part.point_count()).is_none());
    assert!(part.source_vertex(part.point_count()).is_none());
    assert!(part.source_edge(part.piece_count()).is_none());
    assert!(part.walk(part.walk_count()).is_none());
}

pub fn assert_arc(edge: &CanonicalRegionBoundaryEdge<'_, '_, '_>, expected: [i32; 3], dir: ArcDirection) {
    let RegionBoundaryGeometry::Arc { circle, direction } = edge.geometry else {
        panic!("应为解析圆弧");
    };
    assert!(matches!(
        (direction, dir),
        (ArcDirection::Clockwise, ArcDirection::Clockwise)
            | (ArcDirection::Counterclockwise, ArcDirection::Counterclockwise),
    ));
    assert_eq!([rational(circle.h), rational(circle.k), rational(circle.radius_squared)], expected);
}

pub fn integral_point(point: FragmentIntersectionPoint<'_, '_, '_, '_, '_>) -> [i32; 2] {
    match point {
        FragmentIntersectionPoint::Input(point) => [point.x, point.y].map(|coord| {
            assert!(coord.radicand().is_none());
            rational(coord.center())
        }),
        FragmentIntersectionPoint::Constructed(point) => [point.x(), point.y()].map(|coord| {
            let (center, radical) = coord.components();
            assert!(radical.is_none());
            rational(center)
        }),
    }
}

pub fn rational(value: &RationalRef<'_, '_>) -> i32 {
    assert_eq!(value.denominator().limbs(), [1]);
    let magnitude = match value.numerator().magnitude().limbs() {
        [] => 0,
        &[limb] => i32::try_from(limb).unwrap(),
        _ => panic!("测试值超出一个幅值槽"),
    };
    if matches!(value.numerator().sign(), IntegerSign::Negative) { -magnitude } else { magnitude }
}
