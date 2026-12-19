use super::*;
use cosmos_api::AlgebraicProjection;

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);

fn axis(xs: &[i32], frame: Frame<'_>) -> AlgebraicProjection {
    let centers: Vec<_> = xs.iter().enumerate().map(|(i,&x)|(x,10*i as i32)).collect();
    disks(&centers,2).project_onto_line(frame).unwrap()
}

fn check(image: &AlgebraicProjection, [a,b]: [i64;2]) {
    assert_eq!(image.interval_count(),1);
    let row = image.interval(0).unwrap();
    assert_eq!(row.is_point,a==b);
    assert_eq!(row.start.compare_integer(a).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(b).unwrap(),Equal);
}

#[test]
fn quartic_support_gap_has_two_distinct_integer_bounds() {
    // d=10−√(23+16√2)，严格介于 3 和 4 nm 之间。
    let a = cap().project_onto_line(X).unwrap();
    let b = axis(&[11],X);
    assert_eq!(a.compare_gap_nm(&b,3).expect("应可直接判别四次端点之间的间距"),Some(Greater));
    assert_eq!(b.compare_gap_nm(&a,4).unwrap(),Some(Less));
    let span = a.closest_span(&b).unwrap();
    let row = span.interval(0).unwrap();
    assert_eq!(row.start.compare(a.extent().unwrap().end).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(10).unwrap(),Equal);
    drop((a,b));
    let length = span.measure_length(24).unwrap();
    let value = length.length().unwrap();
    let unpack = |words: &[u32]| words.iter().rev().fold(0u128,|v,&x|v.checked_mul(1<<32).unwrap()+u128::from(x));
    assert!(value.fraction_bits<125);
    let unit = 1u128 << value.fraction_bits;
    assert!(unpack(value.lower_numerator) > 3*unit && unpack(value.upper_numerator) < 4*unit);
}

#[test]
fn exact_equality_on_a_scaled_axis_and_an_irrational_norm() {
    for (d,center,low,equal) in [([3,4],(9,12),13,true),([1,1],(5,5),5,false)] {
        let f = Frame::from_integers([13,-7],d);
        let a = disks(&[(0,0)],2).project_onto_line(f).unwrap();
        let b = disks(&[center],2).project_onto_line(f).unwrap();
        // 两中心在轴向上相距 15 或 5√2，圆盘半径之和为 2。
        for (x,y) in [(&a,&b),(&b,&a)] {
            assert_eq!(x.compare_gap_nm(y,low-1).unwrap(),Some(Greater));
            assert_eq!(x.compare_gap_nm(y,low).unwrap(),Some(if equal {Equal} else {Greater}));
            assert_eq!(x.compare_gap_nm(y,low+1).unwrap(),Some(Less));
            assert_eq!(x.compare_gap_nm(y,u64::MAX).unwrap(),Some(Less));
        }
    }
}

#[test]
fn tie_order_follows_the_frame_and_earliest_common_point_wins() {
    for (f,expected) in [(X,[1,3]),(Frame::from_integers([0,0],[-1,0]),[-7,-5])] {
        let a = axis(&[0,8],f);
        let b = axis(&[4],f);
        for (x,y) in [(&a,&b),(&b,&a)] {
            check(&x.closest_span(y).unwrap(),expected);
            assert_eq!(x.compare_gap_nm(y,2).unwrap(),Some(Equal));
        }
    }
    let reflected = axis(&[-11,11],X);
    let truncated = cap().project_onto_line(X).unwrap();
    let segment = reflected.closest_span(&truncated).unwrap();
    let pair = segment.interval(0).unwrap();
    assert_eq!(pair.start.compare_integer(-10).unwrap(),Equal);
    assert_eq!(pair.end.compare(truncated.extent().unwrap().start).unwrap(),Equal);

    let outer = disks(&[(0,0)],26).project_onto_line(X).unwrap();
    let inner = axis(&[-8,1,8],X);
    check(&outer.closest_span(&inner).unwrap(),[-9,-9]);
    assert_eq!(inner.compare_gap_nm(&outer,0).unwrap(),Some(Equal));
    let singleton = axis(&[0],X).intersect(&axis(&[2],X)).unwrap();
    check(&singleton.closest_span(&inner).unwrap(),[1,1]);
    check(&axis(&[-6],X).closest_span(&singleton).unwrap(),[-5,1]);
}

#[test]
fn exact_threshold_distinguishes_both_sides_of_a_sub_ulp_gap() {
    let z = rational(&[],&[1]);
    let one = rational(&[1],&[1]);
    let tiny = rational(&[1],&[0,0,0,16]);
    let frame = Frame::from_limbs([z;2],[one,tiny]);
    let a = disks(&[(0,0)],2).project_onto_line(frame).unwrap();
    // 通过 (x±4e)² 与 x²(1+e²) 的严格次序判定，e=2^-100。
    for (x,y,limit,order) in [(2,4,0,Greater),(3,4,1,Greater),(3,-4,1,Less)] {
        let b = disks(&[(x,y)],2).project_onto_line(frame).unwrap();
        assert_eq!(a.compare_gap_nm(&b,limit).unwrap(),Some(order));
        let segment = a.closest_span(&b).unwrap();
        let row = segment.interval(0).unwrap();
        assert!(!row.is_point);
        assert_eq!(row.start.compare(row.end).unwrap(),Less);
    }
}

#[test]
fn integer_grid_oracle_agrees_for_separated_mixed_and_tied_runs() {
    for (left,right) in [
        (&[-37,-34,-9,-4,0,6,8,15][..],&[-28,-20,-1,4,21][..]),
        (&[-15,-5,4,18,33],&[-21,-10,9,23,27]),
        (&[-9,0,6,15,16,26],&[-23,-6,3,10,22]),
    ] {
        let mut best = None;
        for &x in left {
            for &y in right {
                let start = i64::from(x.max(y))-1;
                let end = i64::from(x.min(y))+1;
                let key = ((start-end).max(0),start.min(end),start);
                best = Some(best.unwrap_or(key).min(key));
            }
        }
        let (width,a,b) = best.unwrap();
        let (p,q) = (axis(left,X),axis(right,X));
        check(&q.closest_span(&p).unwrap(),[a,b]);
        assert_eq!(p.compare_gap_nm(&q,width as u64).unwrap(),Some(Equal));
    }
}

#[test]
fn same_owner_empty_and_frame_errors_have_distinct_contracts() {
    let a = axis(&[0],X);
    let none = axis(&[],X);
    let wrong = axis(&[],Frame::from_integers([0,0],[2,0]));
    assert_eq!(a.compare_gap_nm(&none,0).unwrap(),None);
    let empty = none.closest_span(&a).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.frame().unwrap().direction[0].numerator_limbs(),&[1]);
    assert_eq!(none.closest_span(&wrong).err().unwrap().code,ErrorCode::ContractMismatch);
    assert_eq!(wrong.compare_gap_nm(&none,0).unwrap_err().code,ErrorCode::ContractMismatch);
    let token = CancellationToken::empty();
    let (order,cost) = a.compare_gap_nm_with_cost(&a,0,token).unwrap();
    assert_eq!(order,Some(Equal));
    assert_eq!((cost.projected_edge_count,cost.result_allocation_bytes),(0,0));
    let (point,price) = a.closest_span_with_cost(&a,token).unwrap();
    check(&point,[-1,-1]);
    assert_eq!(cost.borrowed_bytes,a.allocation_bytes()+core::mem::size_of_val(&a) as u64);
    assert_eq!(price.borrowed_bytes,cost.borrowed_bytes);
    assert_eq!(price.result_allocation_bytes,point.allocation_bytes());
    let state = CancellationState::new();
    state.request_cancel();
    let err = a.compare_gap_nm_with_cancel(&wrong,0,state.token()).unwrap_err();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    assert_eq!(a.closest_span_with_cancel(&wrong,state.token()).err().unwrap().code,ErrorCode::Cancelled);
}
