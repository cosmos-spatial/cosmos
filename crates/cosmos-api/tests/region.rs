use cosmos_api::{
    ErrorCode, ErrorStage, IntegerSign, Region, RegionComponentKind, RegionGeometry,
    difference, intersect, symmetric_difference, unite,
};

fn point(region: &Region, index: usize) -> [i64; 2] {
    region.point(index).unwrap().0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        let value = coordinate.center();
        assert_eq!(value.denominator_limbs(), [1]);
        match (value.sign(), value.numerator_limbs()) {
            (IntegerSign::Zero, []) => 0,
            (IntegerSign::Positive, &[word]) => i64::from(word),
            (IntegerSign::Negative, &[word]) => -i64::from(word),
            _ => panic!("矩形端点应为有界整纳米"),
        }
    })
}

fn walk(region: &Region, index: usize) -> Vec<[i64; 2]> {
    let walk = region.walk(index).unwrap();
    let mut vertices: Vec<_> = walk.edges().enumerate().map(|(position, id)| {
        let edge = region.edge(id).unwrap();
        assert!(matches!(edge.geometry, RegionGeometry::Segment { .. }));
        assert_eq!(edge.walk, index);
        assert_eq!(edge.left_component, walk.left_component);
        let next = walk.edge((position + 1) % walk.edge_count()).unwrap();
        assert_eq!(edge.successor, next);
        assert_eq!(edge.endpoints[1], region.edge(next).unwrap().endpoints[0]);
        point(region, edge.endpoints[0])
    }).collect();
    let start = vertices.iter().enumerate().min_by_key(|(_, point)| *point).unwrap().0;
    vertices.rotate_left(start);
    vertices
}

#[test]
fn application_builds_and_reuses_regions_with_only_the_simple_api() {
    let outer = [[0, 0], [6, 0], [6, 5], [0, 5]];
    let hole = [[1, 2], [1, 4], [4, 4], [4, 2]];
    let inner = Region::rectangle([1, 2], [4, 4]).unwrap();
    let changed = {
        let copper = Region::rectangle([0, 0], [6, 5]).unwrap();
        let joined = unite(&copper, &inner).unwrap();
        assert_eq!(joined.walk_count(), 1);
        assert_eq!(walk(&joined, 0), outer);
        let common = intersect(&copper, &inner).unwrap();
        assert_eq!(common.walk_count(), 1);
        assert_eq!(walk(&common, 0), [[1, 2], [4, 2], [4, 4], [1, 4]]);
        let missing = difference(&copper, &inner).unwrap();
        assert_eq!((walk(&missing, 0), walk(&missing, 1)), (outer.to_vec(), hole.to_vec()));
        symmetric_difference(&copper, &inner).unwrap()
    };
    assert_eq!((changed.point_count(), changed.edge_count(), changed.walk_count()), (8, 8, 2));
    assert_eq!((walk(&changed, 0), walk(&changed, 1)), (outer.to_vec(), hole.to_vec()));
    assert_eq!(changed.component_count(), 3);
    let hole = changed.component(2).unwrap();
    assert_eq!(hole.kind, RegionComponentKind::Hole);
    assert_eq!(hole.member_count(), 4);
    for id in hole.members() {
        let edge = changed.edge(id).unwrap();
        assert_eq!((edge.walk, edge.left_component, edge.right_component), (1, 1, 2));
    }
    assert!(changed.point(changed.point_count()).is_none());
    assert!(changed.edge(changed.edge_count()).is_none());
    assert!(changed.walk(changed.walk_count()).is_none());
    assert!(changed.component(changed.component_count()).is_none());

    let recovered = symmetric_difference(&changed, &inner).unwrap();
    assert_eq!(recovered.walk_count(), 1);
    assert_eq!(walk(&recovered, 0), outer);
    let empty = symmetric_difference(&recovered, &recovered).unwrap();
    assert_eq!((empty.point_count(), empty.edge_count(), empty.walk_count(), empty.component_count()), (0, 0, 0, 1));
    assert_eq!(empty.component(0).unwrap().kind, RegionComponentKind::Exterior);
}

#[test]
fn rectangle_checks_source_limits_and_strict_axis_order() {
    let limit = 1_000_000_000;
    let bounds = Region::rectangle([-limit, -limit], [limit, limit]).unwrap();
    let min = -i64::from(limit);
    let max = i64::from(limit);
    assert_eq!(walk(&bounds, 0), [[min, min], [max, min], [max, max], [min, max]]);
    for (lo, hi, code) in [
        ([0, 0], [limit + 1, 2], ErrorCode::CoordinateOutOfRange),
        ([i32::MIN, 0], [1, 2], ErrorCode::CoordinateOutOfRange),
        ([0, 0], [0, 2], ErrorCode::ContractMismatch),
        ([0, 0], [2, 0], ErrorCode::ContractMismatch),
        ([1, 0], [0, 1], ErrorCode::ContractMismatch),
    ] {
        let error = Region::rectangle(lo, hi).err().unwrap();
        assert_eq!((error.code, error.stage), (code, Some(ErrorStage::InputValidation)));
    }
}
