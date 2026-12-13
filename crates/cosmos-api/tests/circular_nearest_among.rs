use core::cmp::Ordering::{Equal,Greater};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{Clockwise,Counterclockwise}, CancellationState,
    CircleTraversal, CircularSource, ClearanceFootKind::{Radial,SegmentInterior}, ClearanceSupport,
    DirectedFragment::{Arc,Segment}, ErrorCode, ErrorStage, Point, RawPoint32,
    SegmentNearestSources, arc_nearest_among, arc_nearest_among_with_cancel,
    circle_nearest_among, circle_nearest_among_with_cancel, segment_nearest_among,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn full() -> CircleTraversal { CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise } }

fn circle(x: i32, y: i32, r: i32) -> ClearanceSupport {
    ClearanceSupport::Circle { center:p(x,y),through:p(x+r,y) }
}

#[test]
fn a_new_radial_minimum_preserves_all_its_occurrences() {
    let lap = CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise };
    let far = ClearanceSupport::Point(p(8,0));
    let near = ClearanceSupport::Point(p(0,-6));
    let targets = [far,far,near,far,near];
    let result = circle_nearest_among(lap,&targets).unwrap().unwrap();
    assert_eq!(result.iter().map(|item| item.0).collect::<Vec<_>>(),[2,4]);
}

#[test]
fn equal_global_distances_do_not_identify_different_parameter_sets() {
    let saved = {
        let targets = [
            ClearanceSupport::Point(p(6,0)), circle(0,9,3),
            ClearanceSupport::Fragment(Segment { start:[-6,4],end:[-6,-4] }),
            circle(0,0,4), circle(0,0,2),
            ClearanceSupport::Fragment(Arc { start:[-6,0],end:[6,0],center:[0,0],direction:Counterclockwise }),
        ];
        let hits = circle_nearest_among(full(),&targets).unwrap().unwrap();
        assert!(matches!(hits.source(),CircularSource::Traversal(_)));
        assert!(!hits.is_empty() && hits.get(usize::MAX).is_none());
        assert_eq!(hits.iter().map(|x| x.0).collect::<Vec<_>>(),[0,1,2,3,5]);
        assert!(hits.positions(5).unwrap().is_none());
        for (index,count) in [2,1,1,1,2].into_iter().enumerate() {
            let set = hits.positions(index).unwrap().unwrap();
            assert_eq!(set.len(),count);
            let feet = set.at(set.get(0).unwrap().lower()).unwrap().unwrap();
            assert_eq!(feet.compare_distance_nm(1).unwrap(),Equal);
            if index == 1 { assert_eq!(feet.kind(),Radial); }
            if index == 2 { assert_eq!(feet.kind(),SegmentInterior); }
        }
        hits.positions(4).unwrap().unwrap()
    };
    let time = |i| ArcClearanceParameter::from_chart_ratio(i,1,2).unwrap();
    assert!(saved.at(time(0)).unwrap().is_none());
    assert_eq!(saved.at(time(3)).unwrap().unwrap().compare_distance_nm(1).unwrap(),Equal);
}

#[test]
fn a_point_a_segment_interior_and_a_nonintegral_radius_have_the_same_exact_minimum() {
    // 三项都达到 5√2−5，位置分属不同象限，直段按两个方向各出现一次。
    let circle = ClearanceSupport::Circle { center:p(-7,-7),through:p(-9,-9) };
    let a = ClearanceSupport::Fragment(Segment { start:[3,7],end:[7,3] });
    let b = ClearanceSupport::Fragment(Segment { start:[7,3],end:[3,7] });
    for targets in [
        [circle,a,ClearanceSupport::Point(p(-5,5)),b],
        [a,b,ClearanceSupport::Point(p(-5,5)),circle],
    ] {
        let hits = circle_nearest_among(full(),&targets).unwrap().unwrap();
        assert_eq!(hits.iter().map(|x| x.0).collect::<Vec<_>>(),[0,1,2,3]);
        for i in 0..4 {
            let set = hits.positions(i).unwrap().unwrap();
            let feet = set.at(set.get(0).unwrap().lower()).unwrap().unwrap();
            assert_eq!(feet.compare_distance_nm(2).unwrap(),Greater);
        }
    }
}

#[test]
fn zero_overlaps_crossings_and_repeated_boundary_contacts_all_survive() {
    let targets = [
        ClearanceSupport::Point(p(0,0)), circle(0,0,5),circle(6,0,5),
        ClearanceSupport::Fragment(Segment { start:[-7,0],end:[7,0] }),
        circle(0,0,4),circle(6,0,5),
    ];
    let hits = circle_nearest_among(full(),&targets).unwrap().unwrap();
    assert_eq!(hits.iter().map(|item| item.0).collect::<Vec<_>>(),[1,2,3,5]);
    for (i,n) in [1,2,3,2].into_iter().enumerate() {
        let set = hits.positions(i).unwrap().unwrap();
        assert_eq!(set.len(),n);
        for run in set.iter() {
            assert_eq!(set.at(run.lower()).unwrap().unwrap().compare_distance_nm(0).unwrap(),Equal);
        }
    }
}

#[test]
fn arc_travel_excludes_winners_outside_the_sweep_and_preserves_real_endpoints() {
    let targets = [p(6,0),p(0,6),p(-5,0),p(0,-5)].map(ClearanceSupport::Point);
    for (start,end,direction) in [([5,0],[0,5],Counterclockwise),([0,5],[5,0],Clockwise)] {
        let src = Arc { start,end,center:[0,0],direction };
        let hits = arc_nearest_among(src,&targets).unwrap().unwrap();
        assert!(matches!(hits.source(),CircularSource::Arc(_)));
        assert_eq!(hits.iter().map(|x| x.0).collect::<Vec<_>>(),[0,1]);
        let index = if start[0] == 5 { 0 } else { 1 };
        let at = hits.positions(index).unwrap().unwrap().get(0).unwrap().lower();
        assert_eq!(at.compare_ratio(0,1).unwrap(),Equal);
    }
}

#[test]
fn extreme_coordinates_leave_an_exact_near_tie_distinguishable() {
    let m = 1_000_000_000;
    let source = CircleTraversal { center:p(-m,-m),start:p(m,m),direction:Clockwise };
    // 两项半径平方相差 2。离源圆较近者的方向有两个对称出现。
    let targets = [p(m-1,m-1),p(m,m-2),p(m-2,m)].map(ClearanceSupport::Point);
    let hits = circle_nearest_among(source,&targets).unwrap().unwrap();
    assert_eq!(hits.iter().map(|x| x.0).collect::<Vec<_>>(),[1,2]);
}

#[test]
fn validate_the_path_and_every_source_before_publication_and_honor_cancellation() {
    let good = Arc { start:[5,0],end:[0,5],center:[0,0],direction:Counterclockwise };
    let wrong = Segment { start:[5,0],end:[0,5] };
    let bad = CircleTraversal { start:p(0,0),..full() };
    assert!(circle_nearest_among(full(),&[]).unwrap().is_none());
    let targets = [circle(0,0,5),circle(0,0,0)];
    for err in [
        circle_nearest_among(bad,&[]).err().unwrap(),arc_nearest_among(wrong,&[]).err().unwrap(),
    ] {
        assert_eq!(err.code,ErrorCode::ContractMismatch);
    }
    let err = arc_nearest_among(good,&targets).err().unwrap();
    assert_eq!((err.code,err.input_index),(ErrorCode::ContractMismatch,Some(1)));
    let hits = arc_nearest_among(good,&targets[..1]).unwrap().unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    for err in [
        circle_nearest_among_with_cancel(bad,&[],state.token()).err().unwrap(),
        arc_nearest_among_with_cancel(wrong,&targets,state.token()).err().unwrap(),
        hits.positions_with_cancel(0,state.token()).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn segment_source_method_items_keep_their_fixed_types() {
    let count = SegmentNearestSources::len;
    let get = SegmentNearestSources::get;
    let positions = SegmentNearestSources::positions;
    let targets = [ClearanceSupport::Point(p(0,0))];
    let hits = segment_nearest_among([p(-1,0),p(1,0)],&targets).unwrap().unwrap();
    assert_eq!(count(&hits),1);
    assert_eq!(get(&hits,0).unwrap().0,0);
    assert_eq!(positions(&hits,0).unwrap().unwrap().len(),1);
}

#[test]
fn neither_the_source_center_nor_an_extension_of_a_partial_arc_can_be_used_as_a_witness() {
    let targets = [p(0,0),p(6,0),p(0,-6),p(6,0)].map(ClearanceSupport::Point);
    let hits = circle_nearest_among(full(),&targets).unwrap().unwrap();
    assert_eq!(hits.iter().map(|entry|entry.0).collect::<Vec<_>>(),[1,2,3]);
    let arc = Arc { start:[5,0],end:[0,5],center:[0,0],direction:Counterclockwise };
    let targets = [p(-5,0),p(6,0),p(0,6)].map(ClearanceSupport::Point);
    let selected = arc_nearest_among(arc,&targets).unwrap().unwrap();
    assert_eq!(selected.iter().map(|entry|entry.0).collect::<Vec<_>>(),[1,2]);
}
