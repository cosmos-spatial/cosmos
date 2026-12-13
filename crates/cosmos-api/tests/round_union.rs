use cosmos_api::{
    AlgebraicPointLocation::{Boundary, Exterior, Interior}, ClearanceSupport, DirectedFragment,
    Point, RawPoint32, RoundSupport, union_round_supports, union_round_supports_with_cancel,
    AlgebraicRegion, ArcDirection, CancellationState, ContourClosure, DirectedContour, Disk, ErrorCode,
    ErrorStage, Region, RegionComponentKind, WireSet, round_support_interior_components,
    symmetric_difference, union_disks,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn item(support: ClearanceSupport, diameter_nm: u32) -> RoundSupport {
    RoundSupport { support, diameter_nm }
}

fn trace(start: [i32; 2], end: [i32; 2], d: u32) -> RoundSupport {
    item(ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }), d)
}

fn pad(x: i32, y: i32, d: u32) -> RoundSupport {
    item(ClearanceSupport::Point(p(x, y)), d)
}

#[test]
fn shared_endpoint_keeps_the_wider_cap_and_the_narrow_stem() {
    let result = union_round_supports(&[
        trace([-12, 0], [0, 0], 2), trace([0, 0], [8, 0], 6), pad(8, 0, 9),
    ]).expect("共享端点的异宽直段与奇数直径焊盘应形成同一份区域");
    assert_eq!(result.locate(p(-9, 2)).unwrap(), Exterior);
    assert_eq!(result.locate(p(-9, 1)).unwrap(), Boundary);
    assert_eq!(result.locate(p(-2, 2)).unwrap(), Interior);
    assert_eq!(result.locate(p(8, 4)).unwrap(), Interior);
    assert_eq!(result.locate(p(8, 5)).unwrap(), Exterior);
    assert_eq!(result.boundary_walk_count(), 1);
}

fn ring(center: [i32; 2], through: [i32; 2], d: u32) -> RoundSupport {
    item(ClearanceSupport::Circle {
        center: p(center[0], center[1]), through: p(through[0], through[1]),
    }, d)
}

fn arc(start: [i32; 2], end: [i32; 2], direction: ArcDirection, d: u32) -> RoundSupport {
    item(ClearanceSupport::Fragment(DirectedFragment::Arc {
        start, end, center: [0, 0], direction,
    }), d)
}

fn buffered(fragments: &[DirectedFragment], diameter: u32) -> AlgebraicRegion {
    let wire = WireSet::from_directed_contours(&[DirectedContour {
        fragments, closure: ContourClosure::Open,
    }]).unwrap();
    wire.buffer_by_diameter(diameter).unwrap()
}

#[test]
fn same_width_matches_wire_even_with_overlapping_reversed_sources() {
    let parts = [
        DirectedFragment::Segment { start: [-7, -7], end: [5, 0] },
        DirectedFragment::Arc {
            center: [0, 0], start: [5, 0], end: [0, 5], direction: ArcDirection::Clockwise,
        },
    ];
    let result = union_round_supports(&[
        item(ClearanceSupport::Fragment(parts[0]), 3),
        item(ClearanceSupport::Fragment(parts[1]), 3),
        trace([5, 0], [-7, -7], 3),
        arc([0, 5], [5, 0], ArcDirection::Counterclockwise, 3),
    ]).unwrap();
    assert_eq!(result.locate(p(0, -5)).unwrap(), Interior);
    assert_eq!(result.locate(p(3, 4)).unwrap(), Exterior);
    let reference = buffered(&parts, 3);
    assert!(AlgebraicRegion::symmetric_difference((&result, &reference)).unwrap().is_empty());
}

#[test]
fn arbitrary_ring_seam_disappears_and_inner_radius_clamps_at_zero() {
    for (d, center, walks) in [(9, Exterior, 2), (10, Interior, 1), (11, Interior, 1)] {
        let result = union_round_supports(&[ring([0, 0], [3, 4], d)]).unwrap();
        assert_eq!(result.locate(p(0, 0)).unwrap(), center);
        assert_eq!(result.boundary_walk_count(), walks);
        assert_eq!(result.locate(p(-3, -4)).unwrap(), Interior);
        let rotated = union_round_supports(&[ring([0, 0], [5, 0], d)]).unwrap();
        assert!(AlgebraicRegion::symmetric_difference((&result, &rotated)).unwrap().is_empty());
    }
    // 合法整圆的对拓点 (3×10⁹,3×10⁹) 超出 P0 和 i32，半径也是无理数。
    let m = 1_000_000_000;
    let wide = union_round_supports(&[ring([m, m], [-m, -m], u32::MAX)]).unwrap();
    assert_eq!(wide.locate(p(m, m)).unwrap(), Exterior);
    assert_eq!(wide.locate(p(-m, -m)).unwrap(), Interior);
}

#[test]
fn mixed_material_with_an_island_supports_reentry_after_input_release() {
    let result = {
        let batch = vec![
            ring([0, 0], [0, 10], 4), pad(0, 0, 4), trace([10, 0], [20, 0], 3),
            arc([5, 0], [0, 5], ArcDirection::Counterclockwise, 2),
        ];
        let material = union_round_supports(&batch).unwrap();
        assert_eq!(round_support_interior_components(&batch).unwrap().component_count(), 3);
        material
    };
    for (x, y, expected) in [
        (0, 0, Interior), (3, 0, Exterior), (3, 4, Interior), (-3, 4, Exterior),
        (0, 8, Boundary), (0, 12, Boundary), (19, 1, Interior), (19, 2, Exterior),
    ] {
        assert_eq!(result.locate(p(x, y)).unwrap(), expected);
    }
    let window = Region::rectangle([-2,-2], [2,2]).unwrap();
    let clipped = AlgebraicRegion::intersect((&result, &window)).unwrap();
    let island = union_disks(&[Disk { center: p(0,0), diameter_nm: 4 }]).unwrap();
    assert!(AlgebraicRegion::symmetric_difference((&clipped, &island)).unwrap().is_empty());
}

#[test]
fn pure_pads_agree_with_disk_union_for_tangency_overlap_and_duplicates() {
    let data = [(0,0,5), (4,0,3), (6,0,3), (4,0,3), (0,0,1), (0,100,0)];
    let disks = data.map(|(x,y,diameter_nm)| Disk { center: p(x,y), diameter_nm });
    let reference = union_disks(&disks).unwrap();
    let batch = data.map(|(x,y,d)| pad(x,y,d));
    let material = union_round_supports(&batch).unwrap();
    let ordinary = material.try_to_region().unwrap().unwrap();
    assert!(symmetric_difference(&reference, &ordinary).unwrap().is_empty());
    let components = round_support_interior_components(&batch).unwrap();
    assert_eq!(components.component_count(), 2);
    assert_eq!((0..ordinary.component_count()).filter(|&i| {
        ordinary.component(i).unwrap().kind == RegionComponentKind::Interior
    }).count(), 2);
}

#[test]
fn overlapping_arc_trace_and_pad_match_separate_exact_operations() {
    let bend = DirectedFragment::Arc {
        center: [0, 0], start: [5, 0], end: [0, 5], direction: ArcDirection::Counterclockwise,
    };
    let stem = DirectedFragment::Segment { start: [0, 5], end: [-7, 5] };
    let result = union_round_supports(&[
        item(ClearanceSupport::Fragment(bend), 3), item(ClearanceSupport::Fragment(stem), 6),
        pad(5, 0, 5), trace([-7, 5], [0, 5], 1),
    ]).unwrap();
    let routed = AlgebraicRegion::unite((&buffered(&[bend], 3), &buffered(&[stem], 6))).unwrap();
    let land = union_disks(&[Disk { center: p(5, 0), diameter_nm: 5 }]).unwrap();
    let expected = AlgebraicRegion::unite((&routed, &land)).unwrap();
    assert!(AlgebraicRegion::symmetric_difference((&result, &expected)).unwrap().is_empty());
}

#[test]
fn empty_zero_invalid_and_cancelled_are_distinct() {
    assert!(union_round_supports(&[]).unwrap().is_empty());
    assert!(union_round_supports(&[pad(0,0,0), ring([0,0],[3,4],0)]).unwrap().is_empty());
    let bad = [pad(2, 3, 1), trace([0, 0], [0, 0], 0), ring([2,2], [2,2], 5)];
    let e = union_round_supports(&bad).err().unwrap();
    assert_eq!((e.code,e.input_index,e.stage), (ErrorCode::ContractMismatch,Some(1),Some(ErrorStage::InputValidation)));
    let state = CancellationState::new();
    state.request_cancel();
    for data in [&[][..], &bad] {
        let e = union_round_supports_with_cancel(data, state.token()).err().unwrap();
        assert_eq!((e.code,e.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
