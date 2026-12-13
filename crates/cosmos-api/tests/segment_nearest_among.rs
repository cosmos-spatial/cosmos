use core::cmp::Ordering::Equal;
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ClearanceFootKind, ClearanceParameter,
    ClearanceSupport, DirectedFragment::{Arc,Segment}, ErrorCode, ErrorStage, Point, RawPoint32,
    segment_nearest_among, segment_nearest_among_with_cancel, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

fn circle(x: i32, y: i32, r: i32) -> ClearanceSupport {
    ClearanceSupport::Circle { center: p(x,y), through: p(x,y-r) }
}

fn ids(source: [Point; 2], targets: &[ClearanceSupport]) -> Vec<u32> {
    segment_nearest_among(source,targets).unwrap().unwrap().iter().map(|item| item.0).collect()
}

#[test]
fn a_new_minimum_discards_all_old_ties_and_keeps_the_new_occurrences() {
    let far = ClearanceSupport::Point(p(1,6));
    let near = ClearanceSupport::Point(p(5,1));
    let targets = [far,far,near,far,near];
    let result = segment_nearest_among([p(0,0),p(8,0)],&targets).unwrap().unwrap();
    assert_eq!(result.iter().map(|item| item.0).collect::<Vec<_>>(), [2,4]);
}

#[test]
fn different_positions_features_and_reversed_occurrences_are_all_retained() {
    let source = [p(0,0),p(10,0)];
    let saved = {
        let targets = [
            ClearanceSupport::Point(p(9,1)),
            ClearanceSupport::Fragment(Segment { start:[2,-1],end:[4,-1] }),
            circle(6,3,2),
            ClearanceSupport::Point(p(0,2)),
            ClearanceSupport::Fragment(Segment { start:[4,-1],end:[2,-1] }),
        ];
        let hits = segment_nearest_among(source,&targets).unwrap().unwrap();
        assert_eq!(hits.source(),source);
        assert_eq!(hits.len(),4);
        assert!(!hits.is_empty() && hits.get(usize::MAX).is_none());
        assert!(hits.positions(4).unwrap().is_none());
        assert_eq!(hits.iter().map(|item| item.0).collect::<Vec<_>>(),[0,1,2,4]);
        for (i,steps) in [9..=9,2..=4,6..=6,2..=4].into_iter().enumerate() {
            let set = hits.positions(i).unwrap().unwrap();
            assert_eq!(set.get(0).unwrap().steps(10).unwrap(),Some(steps));
            let feet = set.at(set.get(0).unwrap().lower()).unwrap().unwrap();
            assert_eq!(feet.compare_distance_nm(1).unwrap(),Equal);
            if i == 1 { assert_eq!(feet.kind(),ClearanceFootKind::Start); }
            if i == 3 { assert_eq!(feet.kind(),ClearanceFootKind::End); }
        }
        // 在左端时最近的是原号 3，但它未达到整个源段的最小值。
        let map = segment_obstacle_map(source,&[]).unwrap();
        let left = map.locate(t(0,1)).unwrap().point();
        let at_left = left.nearest_among(&targets).unwrap().unwrap();
        assert_eq!(at_left.iter().map(|item| item.0).collect::<Vec<_>>(),[3]);
        hits.positions(2).unwrap().unwrap()
    };
    let feet = saved.at(t(3,5)).unwrap().unwrap();
    assert_eq!(feet.kind(),ClearanceFootKind::Radial);
    assert_eq!(feet.get(0).unwrap().compare_nm([6,1]).unwrap(),[Equal,Equal]);
}

#[test]
fn zero_winners_include_both_irrational_crossings_and_a_whole_overlap() {
    let targets = [
        ClearanceSupport::Point(p(0,0)), circle(0,0,3),
        ClearanceSupport::Fragment(Segment { start:[3,1],end:[1,1] }),
        circle(0,5,3), ClearanceSupport::Point(p(-2,1)), circle(0,0,3),
    ];
    let source = [p(-5,1),p(5,1)];
    let hits = segment_nearest_among(source,&targets).unwrap().unwrap();
    assert_eq!(hits.iter().map(|item| item.0).collect::<Vec<_>>(),[1,2,4,5]);
    for i in [0,3] {
        let crossings = hits.positions(i).unwrap().unwrap();
        assert_eq!(crossings.len(),2);
        for run in crossings.iter() {
            assert_eq!(run.steps(100).unwrap(),None);
            let feet = crossings.at(run.lower()).unwrap().unwrap();
            assert_eq!(feet.compare_distance_nm(0).unwrap(),Equal);
        }
    }
    let overlap = hits.positions(1).unwrap().unwrap();
    assert_eq!(overlap.get(0).unwrap().steps(10).unwrap(),Some(6..=8));
    let point = hits.positions(2).unwrap().unwrap();
    assert_eq!(point.get(0).unwrap().steps(10).unwrap(),Some(3..=3));
}

#[test]
fn stationary_source_uses_the_entire_time_domain_and_the_actual_support() {
    let targets = [
        circle(0,0,5), ClearanceSupport::Point(p(3,4)),
        ClearanceSupport::Fragment(Arc {
            start:[5,0],end:[-5,0],center:[0,0],direction:Counterclockwise,
        }), circle(0,0,6),
    ];
    let source = [p(0,0);2];
    let hits = segment_nearest_among(source,&targets).unwrap().unwrap();
    assert_eq!(hits.iter().map(|item| item.0).collect::<Vec<_>>(),[0,1,2]);
    for i in [0,2] {
        let result = hits.positions(i).unwrap().unwrap();
        assert_eq!(result.get(0).unwrap().steps(10).unwrap(),Some(0..=10));
        assert_eq!(result.at(t(2,3)).unwrap().unwrap().finite_count(),None);
    }
    let on = ClearanceSupport::Point(p(0,0));
    assert_eq!(ids(source,&[targets[1],on,circle(0,1,1)]),[1,2]);
}

#[test]
fn a_subnanometre_difference_survives_the_largest_projection_products() {
    let m = 1_000_000_000;
    let source = [p(-m,0),p(0,0)];
    // 第一个目标的最短距离为 √(m²+1)−(m−1)，严格大于 1。
    let targets = [
        circle(1,m,m-1),ClearanceSupport::Point(p(-1,1)),circle(0,m,m-1),
        ClearanceSupport::Fragment(Segment { start:[-10,-1], end:[-4,-1] }),
    ];
    assert_eq!(ids(source,&targets),[1,2,3]);
    assert_eq!(ids([source[1],source[0]],&targets),[1,2,3]);
    assert_eq!(ids(source,&[targets[2],targets[0]]),[0]);
}

#[test]
fn empty_invalid_tail_and_cancellation_are_distinguished() {
    let source = [p(0,0),p(10,0)];
    let input = [ClearanceSupport::Point(p(0,0)),circle(0,0,0)];
    assert!(segment_nearest_among(source,&[]).unwrap().is_none());
    let err = segment_nearest_among(source,&input).err().unwrap();
    assert_eq!((err.code,err.input_index),(ErrorCode::ContractMismatch,Some(1)));
    let hits = segment_nearest_among(source,&input[..1]).unwrap().unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    for err in [
        segment_nearest_among_with_cancel(source,&[],state.token()).err().unwrap(),
        segment_nearest_among_with_cancel(source,&input,state.token()).err().unwrap(),
        hits.positions_with_cancel(0,state.token()).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn a_circle_center_is_not_a_witness_and_a_nonintegral_bound_preserves_ties() {
    let origin = [p(0,0);2];
    let targets = [
        circle(0,0,100),ClearanceSupport::Point(p(1,1)),ClearanceSupport::Point(p(-1,-1)),
        ClearanceSupport::Point(p(2,0)),ClearanceSupport::Point(p(-1,-1)),
    ];
    assert_eq!(ids(origin,&targets),[1,2,4]);
    let m = 1_000_000_000;
    let edge = ClearanceSupport::Point(p(m,m));
    assert_eq!(ids([p(-m,-m);2],&[edge,edge]),[0,1]);
}
