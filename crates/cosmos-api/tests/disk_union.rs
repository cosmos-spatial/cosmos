use cosmos_api::{
    CancellationState, Disk, ErrorCode, ErrorStage, Point, RawPoint32, Region, RegionComponentKind,
    RegionIntersectionDimension as Dim, difference, intersection_dimension, union_disks, union_disks_with_cancel,
};

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn shape(region: &Region) -> (usize, usize, usize, usize) {
    (region.point_count(), region.edge_count(), region.walk_count(), region.component_count())
}

#[test]
fn disk_union_empty_contained_repeated_and_crossing_stay_exact() {
    let empty = disk(0, 0, 0);
    assert_eq!(shape(&union_disks(&[]).unwrap()), (0, 0, 0, 1));
    assert_eq!(shape(&union_disks(&[empty; 17]).unwrap()), (0, 0, 0, 1));
    let extreme = disk(-1_000_000_000, 1_000_000_000, u32::MAX);
    let union = union_disks(&[extreme, empty, extreme]).unwrap();
    assert_eq!(shape(&union), (2, 2, 1, 2));
    let west = union.point(0).unwrap().0[0].center();
    assert_eq!(west.numerator_limbs(), &[1_999_999_999, 1]);
    assert_eq!(west.denominator_limbs(), &[2]);
    assert_eq!(shape(&union_disks(&[extreme; 5]).unwrap()), (2, 2, 1, 2));

    let large = disk(0, 0, 7);
    let inner_tangent = disk(3, 0, 1);
    assert_eq!(shape(&union_disks(&[inner_tangent, large]).unwrap()), (2, 2, 1, 2));
    let a = disk(0, 0, 5);
    let b = disk(3, 0, 7);
    let joined = union_disks(&[a, b, disk(3, 15, 3)]).unwrap();
    let reversed = union_disks(&[disk(3, 15, 3), b, a]).unwrap();
    assert_eq!(shape(&joined), (4, 4, 2, 3));
    assert!(difference(&reversed, &joined).unwrap().is_empty());
    assert!(difference(&joined, &reversed).unwrap().is_empty());
    let rational = union_disks(&[disk(0, 0, 10), disk(6, 0, 10)]).unwrap();
    for id in 0..2 {
        let [x, y] = rational.point(id).unwrap().0;
        assert!(x.radical().is_none() && y.radical().is_none());
        assert_eq!(x.center().numerator_limbs(), &[3]);
        assert_eq!(y.center().numerator_limbs(), &[4]);
        assert_eq!(x.center().denominator_limbs(), &[1]);
        assert_eq!(y.center().denominator_limbs(), &[1]);
    }
}

#[test]
fn disk_union_general_path_keeps_exterior_tangency_and_island_inside_a_hole() {
    let tangent = union_disks(&[disk(0, 0, 5), disk(5, 0, 5)]).unwrap();
    assert_eq!(shape(&tangent), (3, 4, 2, 3));
    assert_eq!(tangent.component(0).unwrap().member_count(), 4);
    let ring_disks = [disk(-13, 0, 24), disk(0, -13, 24), disk(13, 0, 24), disk(0, 13, 24)];
    let ring = union_disks(&ring_disks).unwrap();
    let island = union_disks(&[disk(0, 0, 1)]).unwrap();
    assert_eq!(intersection_dimension(&ring, &island).unwrap(), Dim::Empty);
    let group = [ring_disks.as_slice(), &[disk(0, 0, 1)]].concat();
    let result = union_disks(&group).unwrap();
    let kinds = (0..result.component_count()).map(|i| result.component(i).unwrap().kind).collect::<Vec<_>>();
    assert_eq!(kinds, [RegionComponentKind::Exterior, RegionComponentKind::Interior,
        RegionComponentKind::Interior, RegionComponentKind::Hole]);
    assert_eq!(intersection_dimension(&result, &island).unwrap(), Dim::Area);
    assert!(difference(&island, &result).unwrap().is_empty());
}

#[test]
fn disk_union_observes_cancel_at_input() {
    let state = CancellationState::new();
    state.request_cancel();
    let error = union_disks_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
