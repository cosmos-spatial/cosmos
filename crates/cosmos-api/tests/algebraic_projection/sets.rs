use super::*;
use cosmos_api::AlgebraicProjection;

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);

fn pads(xs: &[i32]) -> AlgebraicProjection {
    let centers: Vec<_> = xs.iter().enumerate().map(|(i,&x)|(x,10*i as i32)).collect();
    disks(&centers,2).project_onto_line(X).unwrap()
}

#[test]
fn contact_is_a_nonempty_point_with_zero_occupied_length() {
    let hit = pads(&[0]).intersect(&pads(&[2])).expect("相接的代数投影须保留单点");
    assert_eq!(hit.interval_count(),1);
    let row = hit.interval(0).unwrap();
    assert!(row.is_point);
    assert_eq!(row.start.compare_integer(1).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(1).unwrap(),Equal);
    let length = hit.measure_length(32).unwrap();
    let bounds = length.length().unwrap();
    assert!(bounds.lower_numerator.is_empty() && bounds.upper_numerator.is_empty());
}

fn verify_integer_membership(image: &AlgebraicProjection, expected: impl Fn(i64)->bool) {
    // 所有端点都是整数。半整数采样同时覆盖每个端点和相邻整数之间的开间。
    let mut pieces = Vec::new();
    let mut first = None;
    for twice in -30..=30 {
        match (first,expected(twice)) {
            (None,true) => first = Some(twice),
            (Some(left),false) => {
                assert_eq!((left%2,(twice-1)%2),(0,0));
                pieces.push((left/2,(twice-1)/2));
                first = None;
            }
            _ => {}
        }
    }
    assert!(first.is_none());
    assert_eq!(image.interval_count(),pieces.len());
    for (i,(a,b)) in pieces.into_iter().enumerate() {
        let row = image.interval(i).unwrap();
        assert_eq!(row.start.compare_integer(a).unwrap(),Equal);
        assert_eq!(row.end.compare_integer(b).unwrap(),Equal);
        assert_eq!(row.is_point,a==b);
    }
}

#[test]
fn closed_sets_keep_all_isolated_contacts_and_can_be_reused_after_release() {
    let left = [-8,-6,-2,0,1,5,10];
    let right = [-6,-4,-1,3,7,9];
    let (join,hit) = {
        let a = pads(&left);
        let b = pads(&right);
        (a.unite(&b).unwrap(),b.intersect(&a).unwrap())
    };
    let covers = |xs:&[i32],k:i64| xs.iter().any(|&x| (k-2*i64::from(x)).abs()<=2);
    let union = |k| covers(&left,k)||covers(&right,k);
    let intersection = |k| covers(&left,k)&&covers(&right,k);
    verify_integer_membership(&join,union);
    verify_integer_membership(&hit,intersection);
    verify_integer_membership(&hit.unite(&join).unwrap(),union);
    verify_integer_membership(&join.intersect(&hit).unwrap(),intersection);
    assert!(hit.gap_count()>=2);
}

#[test]
fn quartic_endpoints_survive_chaining_with_a_rational_projection() {
    let image = cap().project_onto_line(X).unwrap();
    let other = disks(&[(7,0)],2).project_onto_line(image.frame().unwrap().as_frame()).unwrap();
    let common = image.intersect(&other).unwrap();
    let row = common.interval(0).unwrap();
    assert_eq!(row.start.compare_integer(6).unwrap(),Equal);
    assert_eq!(row.end.compare(image.extent().unwrap().end).unwrap(),Equal);
    assert!(row.end.expression_count()>2);
    let joined = other.unite(&image).unwrap();
    drop((other,image));
    let again = joined.intersect(&common).unwrap();
    let held = again.extent().unwrap();
    assert_eq!(held.end.compare(row.end).unwrap(),Equal);
    assert_eq!(joined.extent().unwrap().end.compare_integer(8).unwrap(),Equal);
    let length = common.measure_length(24).unwrap();
    assert!(!length.length().unwrap().lower_numerator.is_empty());
}

#[test]
fn two_sources_can_be_separated_by_less_than_a_binary64_ulp() {
    let zero = rational(&[],&[1]);
    let one = rational(&[1],&[1]);
    let tilt = rational(&[1],&[0,0,0,16]);
    let frame = Frame::from_limbs([zero;2],[one,tilt]);
    let a = disks(&[(0,0)],2).project_onto_line(frame).unwrap();
    let b = disks(&[(2,4)],2).project_onto_line(frame).unwrap();
    let combined = a.unite(&b).unwrap();
    let gap = combined.gap(0).unwrap();
    assert_eq!(gap.start.compare(gap.end).unwrap(),Less);
    assert!(b.intersect(&a).unwrap().is_empty());
}

#[test]
fn frame_is_checked_even_for_empty_sets_and_before_any_result_is_published() {
    let empty = pads(&[]);
    let a = pads(&[1]);
    let zero = rational(&[],&[1]);
    let one = rational(&[1],&[1]);
    let other = disks(&[(1,0)],2).project_onto_line(Frame::from_limbs([zero;2],[one,zero])).unwrap();
    assert!(empty.intersect(&other).unwrap().is_empty());
    assert_eq!(empty.unite(&a).unwrap().interval_count(),1);
    let (_,self_cost) = a.unite_with_cost(&a,CancellationToken::empty()).unwrap();
    let (copy,both) = a.intersect_with_cost(&other,CancellationToken::empty()).unwrap();
    assert_eq!(2*self_cost.borrowed_bytes,both.borrowed_bytes);
    assert_eq!(both.result_allocation_bytes,copy.allocation_bytes());
    assert_eq!(both.projected_edge_count,0);
    for f in [Frame::from_integers([0,0],[-1,0]),Frame::from_integers([1,0],[1,0])] {
        let changed = disks(&[],2).project_onto_line(f).unwrap();
        for out in [empty.unite(&changed),changed.intersect(&empty)] {
            let err = out.err().unwrap();
            assert_eq!((err.code,err.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
        }
        let state = CancellationState::new();
        state.request_cancel();
        let err = a.unite_with_cancel(&changed,state.token()).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn an_expanded_circle_and_a_rounded_corner_have_the_same_support_value() {
    let d = Frame::from_integers([0,0],[1,1]);
    let circle = union_round_supports(&[RoundSupport {
        support:ClearanceSupport::Circle { center:p(0,0),through:p(1,1) },diameter_nm:4,
    }]).unwrap().project_onto_line(d).unwrap();
    let square = AlgebraicRegion::offset_convex_polygon(&[p(-3,-3),p(1,-3),p(1,1),p(-3,1)],2)
        .unwrap().project_onto_line(d).unwrap();
    // 圆的最大参数为 (√2+2)/√2，圆角的最大参数为 1+2/√2。
    let end = circle.extent().unwrap().end;
    let corner = square.extent().unwrap().end;
    assert_ne!(end.expression_count(),corner.expression_count());
    assert_eq!(end.compare(corner).unwrap(),Equal);
    for result in [circle.intersect(&square).unwrap(),square.unite(&circle).unwrap()] {
        assert_eq!(result.interval_count(),1);
        assert_eq!(result.extent().unwrap().end.compare(end).unwrap(),Equal);
    }
}
