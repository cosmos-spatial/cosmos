use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{self,Clockwise as CW,Counterclockwise}, CancellationState,
    CircleTraversal, CircularSource, ClearanceFootKind::{End,Radial,SegmentInterior,Start,WholeSupport},
    ClearanceSupport, DirectedFragment::{self,Arc,Segment}, ErrorCode, ErrorStage, Point, RawPoint32,
    arc_clearance_profile, arc_nearest_positions, circle_nearest_positions, circle_nearest_positions_with_cancel,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(i: u8, n: u64, d: u64) -> ArcClearanceParameter {
    ArcClearanceParameter::from_chart_ratio(i,n,d).unwrap()
}

fn lap(r: i32, direction: ArcDirection) -> CircleTraversal {
    CircleTraversal { center:p(0,0),start:p(r,0),direction }
}

fn arc(start: [i32;2], end: [i32;2], direction: ArcDirection) -> DirectedFragment {
    Arc { start,end,center:[0,0],direction }
}

fn circle(x: i32, y: i32, r: i32) -> ClearanceSupport {
    ClearanceSupport::Circle { center:p(x,y),through:p(x+r,y) }
}

#[test]
fn a_radial_minimum_at_departure_is_repeated_at_the_return_time() {
    let lap = CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise };
    let result = circle_nearest_positions(lap,ClearanceSupport::Point(p(9,0))).unwrap();
    assert_eq!(result.len(),2);
    assert_eq!(result.get(0).unwrap().lower().compare_ratio(0,1).unwrap(),Equal);
    let end = result.get(1).unwrap().lower();
    assert_eq!(end.chart_index(),3);
    assert_eq!(end.compare_ratio(1,1).unwrap(),Equal);
}

#[test]
fn an_irrational_direction_uses_the_correct_chart_in_both_orientations() {
    for (direction,index) in [(Counterclockwise,0),(CW,3)] {
        let set = circle_nearest_positions(lap(5,direction),ClearanceSupport::Point(p(3,3))).unwrap();
        assert!(matches!(set.source(),CircularSource::Traversal(_)));
        assert!(matches!(set.target(),ClearanceSupport::Point(_)));
        assert!(!set.is_empty() && set.get(usize::MAX).is_none());
        assert_eq!(set.iter().len(),1);
        let run = set.get(0).unwrap();
        assert!(run.includes_lower() && run.includes_upper());
        let at = run.lower();
        assert_eq!(at.chart_index(),index);
        assert_eq!(at.compare(run.upper()).unwrap(),Equal);
        assert_eq!(at.compare_ratio(2,5).unwrap(),Greater);
        assert_eq!(at.compare_ratio(3,7).unwrap(),Less);
        let feet = set.at(at).unwrap().unwrap();
        assert_eq!(feet.source().compare_nm([3,4]).unwrap(),[Greater,Less]);
        assert_eq!(feet.compare_distance_nm(0).unwrap(),Greater);
        assert_eq!(feet.compare_distance_nm(1).unwrap(),Less);
        assert!(set.at(t(index,2,5)).unwrap().is_none());
    }
}

#[test]
fn concentric_overlap_crossing_departure_keeps_the_gap_for_both_radii() {
    for r in [5,7] {
        for direction in [Counterclockwise,CW] {
            let target = ClearanceSupport::Fragment(arc([0,-r],[0,r],Counterclockwise));
            let set = circle_nearest_positions(lap(5,direction),target).unwrap();
            assert_eq!(set.len(),2);
            for (run,a,b) in [(0,t(0,0,1),t(0,1,1)),(1,t(3,0,1),t(3,1,1))] {
                let hit = set.get(run).unwrap();
                assert_eq!(hit.lower().compare(a).unwrap(),Equal);
                assert_eq!(hit.upper().compare(b).unwrap(),Equal);
            }
            let feet = set.at(t(3,1,3)).unwrap().unwrap();
            assert_eq!(feet.kind(),Radial);
            assert_eq!(feet.compare_distance_nm((r-5) as u64).unwrap(),Equal);
            assert!(set.at(t(1,1,1)).unwrap().is_none());
        }
    }
}

#[test]
fn departure_at_an_arc_end_is_an_isolated_first_instant() {
    let lower = arc([-7,0],[7,0],Counterclockwise);
    let set = circle_nearest_positions(lap(5,Counterclockwise),ClearanceSupport::Fragment(lower)).unwrap();
    assert_eq!(set.len(),2);
    let first = set.get(0).unwrap();
    assert_eq!(first.lower().compare(first.upper()).unwrap(),Equal);
    assert_eq!(first.upper().compare(t(0,0,1)).unwrap(),Equal);
    let last = set.get(1).unwrap();
    assert_eq!(last.lower().compare(t(1,1,1)).unwrap(),Equal);
    assert_eq!(last.upper().compare(t(3,1,1)).unwrap(),Equal);
    assert!(set.at(t(0,1,1)).unwrap().is_none());
}

#[test]
fn concentric_complements_have_two_isolated_ends_and_no_interior() {
    let upper = arc([5,0],[-5,0],Counterclockwise);
    for lower in [arc([7,0],[-7,0],CW),arc([-7,0],[7,0],Counterclockwise)] {
        let set = arc_nearest_positions(upper,ClearanceSupport::Fragment(lower)).unwrap();
        assert_eq!(set.len(),2);
        assert!(set.at(t(0,1,1)).unwrap().is_none());
        for run in set.iter() {
            assert_eq!(run.lower().compare(run.upper()).unwrap(),Equal);
            assert_eq!(set.at(run.upper()).unwrap().unwrap().compare_distance_nm(2).unwrap(),Equal);
        }
    }
    let opposite = arc([-7,0],[0,-7],Counterclockwise);
    let src = arc([5,0],[0,5],Counterclockwise);
    let disjoint = arc_nearest_positions(src,ClearanceSupport::Fragment(opposite)).unwrap();
    assert_eq!(disjoint.len(),2);
    assert!(disjoint.at(t(0,1,2)).unwrap().is_none());
}

#[test]
fn fixed_center_and_concentric_circle_have_one_whole_minimum_component() {
    let src = arc([0,5],[0,-5],Counterclockwise);
    let segment = Segment { start:[0,0],end:[5,0] };
    for target in [ClearanceSupport::Fragment(segment),ClearanceSupport::Point(p(0,0)),circle(0,0,10)] {
        let set = arc_nearest_positions(src,target).unwrap();
        assert_eq!(set.len(),1);
        assert!(matches!(set.source(),CircularSource::Arc(_)));
        for at in [t(0,0,1),t(0,1,1),t(1,1,1)] {
            assert_eq!(set.at(at).unwrap().unwrap().compare_distance_nm(5).unwrap(),Equal);
        }
    }
    let circle_hit = circle_nearest_positions(lap(5,CW),circle(0,0,5)).unwrap();
    assert_eq!(circle_hit.len(),1);
    assert_eq!(circle_hit.get(0).unwrap().upper().compare(t(3,1,1)).unwrap(),Equal);
    let set = circle_nearest_positions(lap(5,CW),ClearanceSupport::Fragment(
        Segment { start:[0,0],end:[2,0] })).unwrap();
    assert_eq!(set.len(),2);
    assert!(set.at(t(0,1,1)).unwrap().is_none());
}

#[test]
fn an_oblique_segment_normal_is_ranked_by_the_actual_projection() {
    for (start,end) in [([3,7],[7,3]),([7,3],[3,7])] {
        let target = ClearanceSupport::Fragment(Segment { start,end });
        let set = circle_nearest_positions(lap(5,Counterclockwise),target).unwrap();
        assert_eq!(set.len(),1);
        let feet = set.at(set.get(0).unwrap().lower()).unwrap().unwrap();
        assert_eq!(feet.kind(),SegmentInterior);
        assert_eq!(feet.get(0).unwrap().compare_nm([5,5]).unwrap(),[Equal,Equal]);
        assert_eq!(feet.compare_distance_nm(2).unwrap(),Greater);
        assert_eq!(feet.compare_distance_nm(3).unwrap(),Less);
    }
}

#[test]
fn the_two_center_directions_are_needed_for_exterior_and_containment() {
    let src = lap(5,Counterclockwise);
    let outer = circle_nearest_positions(src,circle(10,10,3)).unwrap();
    let feet = outer.at(outer.get(0).unwrap().lower()).unwrap().unwrap();
    assert_eq!(feet.source().compare_nm([3,4]).unwrap(),[Greater,Less]);
    assert_eq!(feet.compare_distance_nm(6).unwrap(),Greater);
    assert_eq!(feet.compare_distance_nm(7).unwrap(),Less);
    let inside = circle_nearest_positions(src,circle(3,4,15)).unwrap();
    assert_eq!(inside.len(),1);
    let feet = inside.at(t(2,1,2)).unwrap().unwrap();
    assert_eq!(feet.source().compare_nm([-3,-4]).unwrap(),[Equal,Equal]);
    assert_eq!(feet.compare_distance_nm(5).unwrap(),Equal);
}

#[test]
fn an_arc_endpoint_projection_and_a_whole_target_at_its_center_are_preserved() {
    let fragment = Arc { center:[4,4],start:[3,4],end:[4,5],direction:CW };
    let set = circle_nearest_positions(lap(2,Counterclockwise),ClearanceSupport::Fragment(fragment)).unwrap();
    assert_eq!(set.len(),1);
    let feet = set.at(t(0,1,2)).unwrap().unwrap();
    assert_eq!(feet.kind(),Start);
    assert_eq!(feet.compare_distance_nm(3).unwrap(),Equal);
    let source = arc([0,5],[5,0],CW);
    let target = Arc { center:[5,0],start:[5,-2],end:[7,0],direction:Counterclockwise };
    let set = arc_nearest_positions(source,ClearanceSupport::Fragment(target)).unwrap();
    assert_eq!(set.len(),1);
    let feet = set.at(t(0,1,1)).unwrap().unwrap();
    assert_eq!((feet.kind(),feet.finite_count()),(WholeSupport,None));
    assert_eq!(feet.compare_distance_nm(2).unwrap(),Equal);
}

#[test]
fn contacts_match_the_threshold_profile_including_a_repeated_seam() {
    let cross = Segment { start:[-6,0],end:[6,0] };
    let target = ClearanceSupport::Fragment(cross);
    let set = circle_nearest_positions(lap(5,CW),target).unwrap();
    assert_eq!(set.len(),3);
    for at in [t(0,0,1),t(1,1,1),t(3,1,1)] {
        assert_eq!(set.at(at).unwrap().unwrap().compare_distance_nm(0).unwrap(),Equal);
    }
    let src = arc([0,-5],[-5,0],Counterclockwise);
    let cut = Segment { start:[1,-8],end:[1,8] };
    let profile = arc_clearance_profile(src,cut,0).unwrap();
    let set = arc_nearest_positions(src,ClearanceSupport::Fragment(cut)).unwrap();
    let mut knots = profile.knots().iter().filter(|k| k.at() == Equal);
    assert_eq!(set.len(),2);
    for run in set.iter() {
        let param = knots.next().unwrap().parameter();
        assert_eq!(run.lower().compare(param).unwrap(),Equal);
        assert_eq!(set.at(param).unwrap().unwrap().compare_distance_nm(0).unwrap(),Equal);
    }
    assert!(knots.next().is_none());
}

#[test]
fn the_true_position_may_be_outside_the_input_window_and_close_to_the_seam() {
    let m = 1_000_000_000;
    let src = CircleTraversal { center:p(-m,-m),start:p(m,m),direction:Counterclockwise };
    let set = circle_nearest_positions(src,ClearanceSupport::Point(p(m,m-1))).unwrap();
    assert_eq!(set.len(),1);
    let at = set.get(0).unwrap().lower();
    assert_eq!(at.chart_index(),3);
    assert_eq!(at.compare_ratio(1,1).unwrap(),Less);
    let feet = set.at(at).unwrap().unwrap();
    assert_eq!(feet.source().compare_nm([m as i64,(m-1) as i64]).unwrap(),[Greater,Greater]);
    assert_eq!(feet.compare_distance_nm(0).unwrap(),Greater);
    assert_eq!(feet.compare_distance_nm(1).unwrap(),Less);
}

#[test]
fn partial_chart_domain_invalid_inputs_and_cancellation_are_checked() {
    let src = arc([5,0],[3,4],Counterclockwise);
    let target = ClearanceSupport::Fragment(Segment { start:[0,10],end:[0,9] });
    let set = arc_nearest_positions(src,target).unwrap();
    assert_eq!(set.len(),1);
    let feet = set.at(t(0,1,2)).unwrap().unwrap();
    assert_eq!(feet.kind(),End);
    assert!(set.at(t(0,1,3)).unwrap().is_none());
    let wrong = Segment { start:[5,0],end:[3,4] };
    for err in [
        arc_nearest_positions(wrong,target).err().unwrap(),
        circle_nearest_positions(lap(0,CW),target).err().unwrap(),
        arc_nearest_positions(src,circle(0,0,0)).err().unwrap(),
        set.at(t(0,3,4)).err().unwrap(),set.at(t(1,1,1)).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    for err in [
        circle_nearest_positions_with_cancel(lap(0,CW),target,state.token()).err().unwrap(),
        set.at_with_cancel(t(0,1,2),state.token()).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
