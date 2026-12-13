use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::Counterclockwise, CircleTraversal,
    ClearanceFootKind::{BothEndpoints, End, Point as TargetPoint, Radial, SegmentInterior, Start, WholeSupport},
    ClearanceObstacle, ClearanceParameter, ClearancePoint, ClearanceSupport,
    DirectedFragment::{Arc, Segment}, Point, RawPoint32, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn fixed(x: i32, y: i32) -> ClearancePoint {
    let map = segment_obstacle_map([p(x,y); 2], &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(1,2).unwrap()).unwrap().point()
}

fn circle(center: Point, through: Point) -> ClearanceSupport {
    ClearanceSupport::Circle { center, through }
}

fn ids(source: ClearancePoint, targets: &[ClearanceSupport]) -> Vec<u32> {
    source.nearest_among(targets).unwrap().unwrap().iter().map(|(id,_)| id).collect()
}

#[test]
fn late_improvement_discards_old_ties_but_keeps_each_new_occurrence() {
    let far = ClearanceSupport::Point(p(8,0));
    let near = ClearanceSupport::Point(p(1,0));
    let targets = [far,far,near,far,near];
    let result = fixed(0,0).nearest_among(&targets).unwrap();
    assert!(result.is_some());
    let result = result.unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result.iter().map(|(i,_)| i).collect::<Vec<_>>(), [2,4]);
    assert!(result.get(2).is_none() && result.get(usize::MAX).is_none());
    assert!(!result.is_empty());
    let (_, feet) = result.get(0).unwrap();
    drop(result);
    assert_eq!(feet.compare_distance_nm(1).unwrap(), Equal);
}

#[test]
fn all_tied_supports_and_all_features_within_a_support_survive() {
    let upper = ClearanceSupport::Fragment(Arc {
        start: [5,0], end: [-5,0], center: [0,0], direction: Counterclockwise,
    });
    let right = ClearanceSupport::Fragment(Segment { start: [5,0], end: [6,0] });
    let left = ClearanceSupport::Fragment(Segment { start: [-6,0], end: [-5,0] });
    let targets = [upper, right, ClearanceSupport::Point(p(0,5)), left, circle(p(0,-1),p(5,0)), upper];
    let answer = fixed(0,-1).nearest_among(&targets).unwrap().unwrap();
    let expected = [(0,BothEndpoints), (1,Start), (3,End), (4,WholeSupport), (5,BothEndpoints)];
    assert_eq!(answer.iter().map(|(i,f)| (i,f.kind())).collect::<Vec<_>>(), expected);
    for (_,feet) in answer.iter() {
        assert_eq!(feet.compare_distance_nm(5).unwrap(), Greater);
        assert_eq!(feet.compare_distance_nm(6).unwrap(), Less);
    }
    assert_eq!(answer.get(0).unwrap().1.finite_count(), Some(2));
    assert_eq!(answer.get(3).unwrap().1.finite_count(), None);
}

#[test]
fn mixed_features_have_the_same_exact_metric_despite_unrelated_formulas() {
    let point = fixed(0,0);
    let targets = [
        circle(p(3,0),p(5,0)), circle(p(4,0),p(7,0)), circle(p(0,0),p(0,1)),
        ClearanceSupport::Point(p(1,0)),
        ClearanceSupport::Fragment(Segment { start: [1,-3], end: [1,6] }),
    ];
    let nearest = point.nearest_among(&targets).unwrap().unwrap();
    let kinds = [Radial, Radial, WholeSupport, TargetPoint, SegmentInterior];
    assert_eq!(nearest.len(), kinds.len());
    for (j, (index, feet)) in nearest.iter().enumerate() {
        assert_eq!((index,feet.kind()), (j as u32,kinds[j]));
        assert_eq!(feet.compare_distance_nm(0).unwrap(), Greater);
        assert_eq!(feet.compare_distance_nm(1).unwrap(), Equal);
        assert_eq!(feet.compare_distance_nm(u64::MAX).unwrap(), Less);
    }
    let zero = [targets[0], circle(p(5,0),p(0,0)), ClearanceSupport::Point(p(0,0)),
        ClearanceSupport::Fragment(Segment { start: [1,1], end: [-1,-1] })];
    assert_eq!(ids(point, &zero), [1,2,3]);
    for (_,feet) in point.nearest_among(&zero).unwrap().unwrap().iter() {
        assert_eq!(feet.compare_distance_nm(0).unwrap(), Equal);
    }
}

#[test]
fn two_radical_order_preserves_conjugate_cases_and_equal_absolute_differences() {
    let origin = fixed(0,0);
    let a = circle(p(3,0),p(4,1)); // 3−√2
    let b = circle(p(4,0),p(6,1)); // 4−√5
    let c = circle(p(1,0),p(4,1)); // √10−1，与 a 的平方距离常数项相同
    let d = circle(p(1,1),p(4,1)); // 3−√2，查询点位于圆内
    assert_eq!(ids(origin, &[a,b,c,d]), [0,3]);
    assert_eq!(ids(origin, &[c,b,a]), [2]);
    assert_eq!(ids(origin, &[a,c]), [0]);
    assert_eq!(ids(origin, &[c,a]), [1]);
    // 半径与中心距之和为 5，真实差的绝对值为 3。平方引入的伪根不能产生并列。
    let inner = circle(p(1,0),p(5,0));
    assert_eq!(ids(origin, &[inner,ClearanceSupport::Point(p(5,0))]), [0]);
    // 两次比较最后的平方差均为零。第二次的 K 为正，不能据平方差报并列。
    let one = circle(p(2,0),p(3,0));
    let equal = circle(p(3,0),p(5,0));
    let farther = circle(p(4,0),p(5,0));
    assert_eq!(ids(origin, &[equal,one]), [0,1]);
    assert_eq!(ids(origin, &[farther,one]), [1]);
}

#[test]
fn line_and_arc_nested_radicals_recover_exact_threshold_ties() {
    let ring = circle(p(0,0), p(1,1));
    let line = segment_obstacle_map([p(0,1),p(4,1)], &[
        ClearanceObstacle { support: ring, threshold_nm: 1 },
    ]).unwrap();
    let first = line.locate(line.get(1).unwrap().parameter()).unwrap().point();
    let axis = ClearanceSupport::Fragment(Segment { start: [0,0], end: [4,0] });
    assert_eq!(ids(first, &[ring,axis]), [0,1]);
    assert_eq!(first.nearest_on(ring).unwrap().compare_distance_nm(1).unwrap(), Equal);

    let path = CircleTraversal { center: p(0,0), start: p(5,0), direction: Counterclockwise };
    let ring = circle(p(5,0),p(6,1));
    let arc = circle_obstacle_map(path, &[ClearanceObstacle { support: ring, threshold_nm: 1 }]).unwrap();
    let constant = circle(p(0,0),p(4,0));
    let targets = [constant, ring, ClearanceSupport::Point(p(0,0))];
    let mut count = 0;
    for event in arc.iter().skip(1).take(arc.len()-2) {
        let point = arc.locate(event.parameter()).unwrap().point();
        let answer = point.nearest_among(&targets).unwrap().unwrap();
        assert_eq!(answer.iter().map(|(i,_)| i).collect::<Vec<_>>(), [0,1]);
        for (_,feet) in answer.iter() {
            assert_eq!(feet.compare_distance_nm(1).unwrap(), Equal);
        }
        count += 1;
    }
    assert_eq!(count, 4);
}

#[test]
fn equality_is_not_a_band_and_the_extreme_threshold_does_not_overflow() {
    let path = CircleTraversal { center: p(0,0), start: p(3,0), direction: Counterclockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let targets = [ClearanceSupport::Point(p(0,4)), ClearanceSupport::Point(p(0,2))];
    let near = map.locate(ArcClearanceParameter::from_chart_ratio(1,1,u64::MAX).unwrap()).unwrap().point();
    let equal = map.locate(ArcClearanceParameter::from_chart_ratio(0,1,1).unwrap()).unwrap().point();
    assert_eq!(ids(near, &targets), [1]);
    assert_eq!(ids(equal, &targets), [0,1]);

    let m = 1_000_000_000;
    let path = CircleTraversal { center: p(-m,-m), start: p(m,m), direction: Counterclockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let far = map.locate(ArcClearanceParameter::from_chart_ratio(1,1,1).unwrap()).unwrap().point();
    let corner = ClearanceSupport::Point(p(m,m));
    let feet = far.nearest_on(corner).unwrap();
    // √32×10⁹ nm 超过 u32::MAX。
    assert_eq!(feet.compare_distance_nm(5_656_854_249).unwrap(), Greater);
    assert_eq!(feet.compare_distance_nm(5_656_854_250).unwrap(), Less);
    assert_eq!(feet.compare_distance_nm(u64::MAX).unwrap(), Less);
    let normal = ClearanceSupport::Fragment(Segment { start: [m,-m], end: [-m,m] });
    assert_eq!(ids(far, &[corner,normal,ClearanceSupport::Point(p(0,0))]), [1,2]);
}

#[test]
fn empty_inputs_invalid_tails_and_cancellation_have_separate_outcomes() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let source = fixed(0,0);
    let point = ClearanceSupport::Point(p(0,0));
    let invalid = circle(p(0,0),p(0,0));
    assert!(source.nearest_among(&[]).unwrap().is_none());
    assert_eq!(ids(source, &[point]), [0]);
    let err = source.nearest_among(&[point,invalid]).err().unwrap();
    assert_eq!((err.code,err.input_index), (ErrorCode::ContractMismatch,Some(1)));
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let feet = source.nearest_on(point).unwrap();
    for err in [
        source.nearest_among_with_cancel(&[],cancel.token()).err().unwrap(),
        source.nearest_among_with_cancel(&[invalid],cancel.token()).err().unwrap(),
        feet.compare_distance_nm_with_cancel(u64::MAX,cancel.token()).unwrap_err(),
    ] {
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
