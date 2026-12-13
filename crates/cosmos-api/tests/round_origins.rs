use cosmos_api::{
    ClearanceSupport, DirectedFragment, RegionIntersectionDimension::Curve, RoundSupport,
    AlgebraicBoundaryPieceView as View, AlgebraicDistanceGeometry as Distance, AlgebraicScalarView,
    CancellationState, DistanceGeometry, ErrorCode, ErrorStage, Point as P, RawPoint32,
    RegionIntersectionDimension::{Area,Empty,Point}, nearest_algebraic_points,
    relate_regions, trace_round_intersection, trace_round_intersection_with_cancel, union_round_supports,
    with_exact_export,
};

fn line(start: i32, end: i32, y: i32, diameter_nm: u32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start:[start,y], end:[end,y] }),
        diameter_nm,
    }
}

#[test]
fn one_curve_can_have_six_occurrence_pairs() {
    let a = line(0,10,0,3);
    let b = line(0,10,4,5);
    let result = trace_round_intersection(&[a,a],&[b,b,b]).expect("保留六种原料配对");
    assert_eq!(result.dimension(),Curve);
    assert_eq!((result.curve_count(),result.point_count()),(1,0));
    let row = result.curve(0).unwrap();
    assert_eq!(row.left,&[0,1]);
    assert_eq!(row.right,&[0,1,2]);
}

fn point(x:i32,y:i32) -> P { P::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn pad(x:i32,y:i32,d:u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(point(x,y)), diameter_nm:d }
}

fn at(coords: [AlgebraicScalarView<'_>;2], x:i32, y:i32) {
    let pair = nearest_algebraic_points(Distance::PointView(coords),DistanceGeometry::Point(point(x,y)).into())
        .unwrap().unwrap();
    assert_eq!(pair.distance_nm().compare_integer_nm(0).unwrap(),core::cmp::Ordering::Equal);
}

#[test]
fn different_sources_along_an_edge_and_a_pad_only_touching_the_endpoint() {
    let left = [line(0,10,0,4), line(14,4,0,4), pad(0,0,0), pad(4,0,4)];
    let right = [pad(0,0,0),line(0,14,4,4)];
    let expected = [(0,4,&[0][..]), (4,10,&[0,1][..]), (10,14,&[1][..])];
    for (l,r,swap) in [(&left[..], &right[..],false),(&right[..], &left[..],true)] {
        let t = trace_round_intersection(l,r).unwrap();
        assert_eq!((t.curve_count(),t.point_count()),(3,0));
        for (j,(x,u,sources)) in expected.iter().copied().enumerate() {
            let row = t.curve(j).unwrap();
            let View::Segment(s) = row.geometry else { panic!("应为直边") };
            at(s.endpoints[0],x,2);
            at(s.endpoints[1],u,2);
            let (a,b) = if swap { (row.right,row.left) } else { (row.left,row.right) };
            assert_eq!((a,b),(sources,&[1][..]));
        }
        assert!(t.curve(3).is_none() && t.point(0).is_none());
    }
}

#[test]
fn all_incident_occurrences_are_listed_once_per_isolated_point() {
    // 不同半径的闭盘从同侧贴着同一点。一个原料的多个圆弧分片只计一次。
    let l = [pad(-2,0,4),pad(-3,0,6),pad(-2,0,4),pad(20,0,4)];
    let r = [pad(24,0,4),pad(2,0,4),pad(5,0,10),pad(0,0,0)];
    let t = trace_round_intersection(&l,&r).unwrap();
    assert_eq!(t.dimension(),Point);
    assert_eq!((t.curve_count(),t.point_count()),(0,2));
    let first = t.point(0).unwrap();
    at(first.coordinates,0,0);
    assert_eq!(first.left,&[0,1,2]);
    assert_eq!(first.right,&[1,2]);
    let last = t.point(1).unwrap();
    at(last.coordinates,22,0);
    assert_eq!((last.left,last.right),(&[3][..],&[0][..]));
    assert!(t.point(usize::MAX).is_none() && t.curve(0).is_none());
}

#[test]
fn ring_wall_contacts_and_partial_boundary_sources_survive_input_release() {
    let ring = RoundSupport {
        support: ClearanceSupport::Circle { center: point(0,0), through: point(3,4) }, diameter_nm:4,
    };
    let count = with_exact_export(|| trace_round_intersection(&[ring,ring], &[pad(0,0,6)]), |t| {
        assert_eq!(t.dimension(),Curve);
        for j in 0..t.curve_count() {
            let row = t.curve(j).unwrap();
            assert!(matches!(row.geometry,View::Arc(_)));
            assert_eq!((row.left,row.right),(&[0,1][..],&[0][..]));
        }
        Ok(t.curve_count())
    }).unwrap();
    assert!(count > 1);
}

#[test]
fn area_and_both_residues_move_together_and_remain_usable() {
    let t = {
        let l = [pad(30,0,6),line(0,8,0,4),pad(20,0,4)];
        let r = [pad(24,0,4),pad(30,0,6),line(0,8,4,4)];
        trace_round_intersection(&l,&r).unwrap()
    };
    assert_eq!((t.dimension(),t.curve_count(),t.point_count()),(Area,1,1));
    let c = t.curve(0).unwrap();
    let p = t.point(0).unwrap();
    assert_eq!((c.left,c.right),(&[1][..],&[2][..]));
    assert_eq!((p.left,p.right),(&[2][..],&[0][..]));
    at(p.coordinates,22,0);
    let (area,curves,points) = t.into_intersection().into_parts();
    let disk = union_round_supports(&[pad(30,0,6)]).unwrap();
    assert!(relate_regions(&area,&disk).unwrap().same_set());
    drop(area);
    assert_eq!(curves.len(),1);
    drop(curves);
    at(points.point(0).unwrap(),22,0);
}

#[test]
fn shared_input_absorbs_all_low_dimension_contacts_and_empty_still_validates() {
    let all = [line(0,10,0,4),line(0,10,4,4)];
    let t = trace_round_intersection(&all,&all).unwrap();
    assert_eq!((t.dimension(),t.curve_count(),t.point_count()),(Area,0,0));
    assert!(!t.into_intersection().area().is_empty());
    let none = trace_round_intersection(&[],&all).unwrap();
    assert_eq!(none.dimension(),Empty);
    assert!(none.into_intersection().is_empty());
    let e = trace_round_intersection(&[pad(0,0,0)],&[line(0,0,0,0)]).err().unwrap();
    assert_eq!((e.code,e.input_index),(ErrorCode::ContractMismatch,Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    let e = trace_round_intersection_with_cancel(&[],&[],state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn three_page_combinations_keep_each_source_line_with_its_own_geometry() {
    // 共盘、共边、相切各放在不同位置。每次只启用两种几何。
    let left = [pad(40,0,4),line(0,8,0,4),pad(20,0,4)];
    let right = [pad(40,0,4),line(0,8,4,4),pad(24,0,4)];
    for skip in 0..3 {
        let mut input = left;
        input[skip].diameter_nm = 0;
        let t = trace_round_intersection(&input,&right).unwrap();
        assert_eq!(t.dimension(),if skip == 0 { Curve } else { Area });
        assert_eq!(t.curve_count(),usize::from(skip != 1));
        assert_eq!(t.point_count(),usize::from(skip != 2));
        if let Some(c) = t.curve(0) {
            assert_eq!((c.left,c.right),(&[1][..],&[1][..]));
            assert!(matches!(c.geometry,View::Segment(_)));
        }
        if let Some(p) = t.point(0) {
            assert_eq!((p.left,p.right),(&[2][..],&[2][..]));
            at(p.coordinates,22,0);
        }
        assert_eq!(t.into_intersection().area().is_empty(),skip==0);
    }
}
