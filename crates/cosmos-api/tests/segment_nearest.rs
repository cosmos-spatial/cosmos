use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ClearanceFootKind::*, ClearanceParameter,
    ClearanceSupport, DirectedFragment::{Arc, Segment}, ErrorCode, ErrorStage, Point as InputPoint,
    RawPoint32, segment_nearest_positions, segment_nearest_positions_with_cancel,
};

fn p(x: i32, y: i32) -> InputPoint { InputPoint::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

fn circle(r: i32) -> ClearanceSupport {
    ClearanceSupport::Circle { center: p(0,0), through: p(r,0) }
}

fn upper() -> ClearanceSupport {
    ClearanceSupport::Fragment(Arc {
        start: [5,0], end: [-5,0], center: [0,0], direction: Counterclockwise,
    })
}

#[test]
fn parallel_offset_preserves_the_whole_projected_interval() {
    let source = [p(0,0),p(8,0)];
    let target = ClearanceSupport::Fragment(Segment { start: [2,1], end: [6,1] });
    let result = segment_nearest_positions(source,target).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.get(0).unwrap().steps(8).unwrap(), Some(2..=6));
}

#[test]
fn positive_and_zero_parallel_runs_are_closed_and_keep_the_original_direction() {
    for y in [0,3] {
        let target = ClearanceSupport::Fragment(Segment { start: [6,y], end: [2,y] });
        for (a,b,lo,hi) in [(10,0,4,8),(0,10,2,6),(2,6,0,10)] {
            let source = [p(a,0),p(b,0)];
            let set = segment_nearest_positions(source,target).unwrap();
            assert_eq!(set.source(),source);
            assert!(matches!(set.target(),ClearanceSupport::Fragment(
                Segment { start:[6,a],end:[2,b] }) if a==y && b==y));
            assert!(!set.is_empty() && set.get(usize::MAX).is_none());
            assert_eq!(set.iter().len(),1);
            let run = set.get(0).unwrap();
            assert!(run.includes_lower() && run.includes_upper());
            assert_eq!(run.steps(10).unwrap(),Some(lo..=hi));
            assert_eq!(set.at(run.lower()).unwrap().unwrap().kind(),if a>b {Start} else {End});
            assert_eq!(set.at(run.upper()).unwrap().unwrap().kind(),if a>b {End} else {Start});
            let middle = set.at(t(1,2)).unwrap().unwrap();
            assert_eq!(middle.kind(),SegmentInterior);
            assert_eq!(middle.compare_distance_nm(y as u64).unwrap(),Equal);
            if lo>0 { assert!(set.at(t(0,1)).unwrap().is_none()); }
        }
    }
}

#[test]
fn source_or_target_endpoint_can_determine_the_minimum() {
    let source = [p(0,0),p(4,2)];
    let target = ClearanceSupport::Point(p(1,1));
    let set = segment_nearest_positions(source,target).unwrap();
    assert_eq!(set.get(0).unwrap().steps(10).unwrap(),Some(3..=3));
    assert!(set.at(t(1,3)).unwrap().is_none());
    let feet = set.at(t(3,10)).unwrap().unwrap();
    assert_eq!(feet.source().compare_nm([1,1]).unwrap(), [Greater,Less]);
    assert_eq!(feet.get(0).unwrap().compare_nm([1,1]).unwrap(), [Equal,Equal]);
    let target = ClearanceSupport::Fragment(Segment { start: [6,1], end: [6,9] });
    let set = segment_nearest_positions(source,target).unwrap();
    let feet = set.at(t(1,1)).unwrap().unwrap();
    assert_eq!(feet.kind(),SegmentInterior);
    assert_eq!(feet.compare_distance_nm(2).unwrap(), Equal);
    assert!(set.at(t(9,10)).unwrap().is_none());
}

#[test]
fn distinct_arc_endpoint_minima_do_not_fill_the_gap() {
    let set = segment_nearest_positions([p(-7,-2),p(7,-2)],upper()).unwrap();
    assert_eq!(set.len(),2);
    for (i,n,kind) in [(0,2,End),(1,12,Start)] {
        let run = set.get(i).unwrap();
        assert_eq!(run.steps(14).unwrap(),Some(n..=n));
        let feet = set.at(run.lower()).unwrap().unwrap();
        assert_eq!(feet.kind(),kind);
        assert_eq!(feet.compare_distance_nm(2).unwrap(),Equal);
    }
    assert!(set.at(t(1,2)).unwrap().is_none());
    let set = segment_nearest_positions([p(0,-1),p(0,-3)],upper()).unwrap();
    let ties = set.at(t(0,1)).unwrap().unwrap();
    assert_eq!((ties.kind(),ties.finite_count()),(BothEndpoints,Some(2)));
}

#[test]
fn radial_minimum_tangency_and_interior_maximum_are_distinct() {
    for target in [circle(5),upper()] {
        for y in [5,6] {
            let set = segment_nearest_positions([p(-5,y),p(5,y)],target).unwrap();
            assert_eq!(set.len(),1);
            assert_eq!(set.get(0).unwrap().steps(8).unwrap(),Some(4..=4));
            let feet = set.at(t(1,2)).unwrap().unwrap();
            assert_eq!(feet.kind(),Radial);
            assert_eq!(feet.compare_distance_nm((y-5) as u64).unwrap(),Equal);
        }
    }
    let inside = segment_nearest_positions([p(-3,0),p(3,0)],circle(5)).unwrap();
    assert_eq!(inside.len(),2);
    assert!(inside.at(t(1,2)).unwrap().is_none());
    for i in [0,1] {
        assert_eq!(inside.at(t(i,1)).unwrap().unwrap().compare_distance_nm(2).unwrap(),Equal);
    }
}

#[test]
fn two_irrational_crossings_remain_exact_and_can_be_decoded_after_the_query() {
    let source = [p(-5,1),p(5,1)];
    let arc = Arc { start: [3,0], end: [-3,0], center: [0,0], direction: Counterclockwise };
    let profile = cosmos_api::segment_clearance_profile(source,arc,0).unwrap();
    let mut cuts = profile.knots().iter().filter(|k| k.at() == Equal);
    let hits = segment_nearest_positions(source,circle(3)).unwrap();
    assert_eq!(hits.len(),2);
    for (i,run) in hits.iter().enumerate() {
        let x = cuts.next().unwrap().parameter();
        assert_eq!(run.lower().compare(x).unwrap(),Equal);
        assert_eq!(run.upper().compare(x).unwrap(),Equal);
        assert_eq!(run.steps(1000).unwrap(),None);
        let feet = hits.at(x).unwrap().unwrap();
        assert_eq!(feet.compare_distance_nm(0).unwrap(),Equal);
        let expected = [if i==0 {Less} else {Greater},Equal];
        assert_eq!(feet.source().compare_nm([0,1]).unwrap(),expected);
        assert_eq!(feet.get(0).unwrap().compare_nm([0,1]).unwrap(),expected);
    }
    assert!(cuts.next().is_none() && hits.at(t(1,2)).unwrap().is_none());
}

#[test]
fn stationary_center_preserves_the_product_of_time_and_the_entire_support() {
    for target in [circle(5),upper()] {
        let set = segment_nearest_positions([p(0,0);2],target).unwrap();
        assert_eq!(set.get(0).unwrap().steps(9).unwrap(),Some(0..=9));
        for at in [t(0,1),t(2,3),t(1,1)] {
            let feet = set.at(at).unwrap().unwrap();
            assert_eq!((feet.kind(),feet.finite_count()),(WholeSupport,None));
            assert_eq!(core::mem::discriminant(&feet.target()),core::mem::discriminant(&target));
            assert_eq!(feet.compare_distance_nm(5).unwrap(),Equal);
        }
    }
}

#[test]
fn a_moving_path_can_attain_an_entire_arc_only_at_its_last_point() {
    let right = ClearanceSupport::Fragment(Arc {
        start: [0,-5], end: [0,5], center: [0,0], direction: Counterclockwise,
    });
    let set = segment_nearest_positions([p(-1,0),p(0,0)],right).unwrap();
    assert_eq!(set.len(),1);
    assert_eq!(set.get(0).unwrap().steps(7).unwrap(),Some(7..=7));
    let feet = set.at(t(1,1)).unwrap().unwrap();
    assert_eq!((feet.kind(),feet.finite_count()),(WholeSupport,None));
    assert_eq!(feet.compare_distance_nm(5).unwrap(),Equal);
}

#[test]
fn full_span_projects_and_orders_without_rounding_the_large_denominator() {
    let m = 1_000_000_000;
    let source = [p(-m,-m),p(m,m)];
    let target = ClearanceSupport::Circle { center: p(-m,m), through: p(0,m) };
    let set = segment_nearest_positions(source,target).unwrap();
    assert_eq!(set.get(0).unwrap().steps(2).unwrap(),Some(1..=1));
    let feet = set.at(t(1,2)).unwrap().unwrap();
    assert_eq!(feet.compare_distance_nm(414_213_562).unwrap(),Greater);
    assert_eq!(feet.compare_distance_nm(414_213_563).unwrap(),Less);
    let point = ClearanceSupport::Point(p(1,0));
    let set = segment_nearest_positions(source,point).unwrap();
    assert!(set.at(t(1,2)).unwrap().is_none());
    let at = set.get(0).unwrap().lower();
    assert_eq!(at.compare_ratio(2_000_000_001,4_000_000_000).unwrap(),Equal);
    assert_eq!(set.at(at).unwrap().unwrap().source().compare_nm([0,1]).unwrap(),[Greater,Less]);
}

#[test]
fn invalid_and_cancelled_queries_do_not_publish() {
    let source = [p(0,0);2];
    assert_eq!(segment_nearest_positions(source,circle(0)).err().unwrap().code,ErrorCode::ContractMismatch);
    let state = CancellationState::new();
    let set = segment_nearest_positions(source,upper()).unwrap();
    state.request_cancel();
    for err in [
        segment_nearest_positions_with_cancel(source,circle(0),state.token()).err().unwrap(),
        set.at_with_cancel(t(1,2),state.token()).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
