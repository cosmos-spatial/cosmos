use cosmos_api::{
    CancellationState, ErrorCode, ErrorStage, RawPoint32, Region, RegionIntersectionDimension as Dim,
    buffer_points, buffer_points_by_diameter, buffer_points_by_diameter_with_cancel, create_point_set_i32,
    difference, intersect, intersect_ordinary, intersection_dimension, intersection_dimension_with_cancel,
    intersects, touches,
};

fn disk(x: i32, y: i32, d: u32) -> Region {
    let point = create_point_set_i32(&[RawPoint32::new(x, y)]).unwrap();
    buffer_points_by_diameter(&point, d).unwrap()
}

#[test]
fn singleton_disk_odd_diameter_ordinary_and_boolean_results() {
    let a = disk(0, 0, 5);
    let tangent = disk(5, 0, 5);
    let overlap = disk(3, 0, 5);
    let separate = disk(6, 0, 5);
    assert_eq!((a.point_count(), a.edge_count(), a.walk_count(), a.component_count()), (2, 2, 1, 2));
    for id in 0..2 {
        let x = a.point(id).unwrap().0[0].center();
        assert_eq!(x.numerator_limbs(), &[5]);
        assert_eq!(x.denominator_limbs(), &[2]);
        assert!(a.point(id).unwrap().0[0].radical().is_none());
        assert_eq!(a.edge(id).unwrap().endpoints, [id, 1 - id]);
    }
    for (b, expected) in [(&tangent, Dim::Point), (&overlap, Dim::Area), (&separate, Dim::Empty), (&a, Dim::Area)] {
        assert_eq!(intersection_dimension(&a, b).unwrap(), expected);
        assert_eq!(intersects(&a, b).unwrap(), expected != Dim::Empty);
        assert_eq!(touches(&a, b).unwrap(), expected == Dim::Point);
        let ordinary = intersect_ordinary(&a, b).unwrap();
        assert_eq!(ordinary.dimension(), expected);
        assert_eq!(ordinary.isolated_points().point_count(), usize::from(expected == Dim::Point));
    }
    let lens = intersect(&a, &overlap).unwrap();
    assert_eq!((lens.point_count(), lens.edge_count(), lens.walk_count(), lens.component_count()), (2, 2, 1, 2));
    assert_eq!(intersection_dimension(&lens, &overlap).unwrap(), Dim::Area);
    assert_eq!(intersection_dimension(&lens, &disk(-2, 0, 1)).unwrap(), Dim::Empty);
    assert_eq!(intersection_dimension(&lens, &disk(5, 0, 1)).unwrap(), Dim::Empty);
    assert!(difference(&lens, &a).unwrap().is_empty());
    let inner = disk(0, 0, 2);
    let annulus = difference(&a, &inner).unwrap();
    assert_eq!(intersection_dimension(&annulus, &disk(0, 0, 1)).unwrap(), Dim::Empty);
    assert_eq!(intersection_dimension(&annulus, &inner).unwrap(), Dim::Curve);
}

#[test]
fn singleton_disk_full_public_radius_and_pre_cancel() {
    let center = create_point_set_i32(&[RawPoint32::new(-960_000_000, -720_000_000)]).unwrap();
    let a = buffer_points(&center, 2_200_000_000).unwrap();
    let b = disk(960_000_000, 720_000_000, 400_000_000);
    assert_eq!(intersection_dimension(&a, &b).unwrap(), Dim::Point);
    assert!(touches(&a, &b).unwrap());
    let west = a.point(0).unwrap().0[0].center();
    assert_eq!(west.numerator_limbs(), &[3_160_000_000]);
    assert_eq!(west.denominator_limbs(), &[1]);
    let max = buffer_points(&center, u32::MAX).unwrap();
    assert_eq!(intersection_dimension(&max, &b).unwrap(), Dim::Area);
    let state = CancellationState::new();
    state.request_cancel();
    let error = buffer_points_by_diameter_with_cancel(&center, 5, state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let error = intersection_dimension_with_cancel(&a, &b, state.token()).unwrap_err();
    assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));
}
