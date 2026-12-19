use super::*;
use cosmos_api::AlgebraicProjection;

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);

fn equivalent(a: &AlgebraicProjection, b: &AlgebraicProjection) {
    assert_eq!(a.interval_count(),b.interval_count());
    assert_eq!(a.gap_count(),b.gap_count());
    for i in 0..a.interval_count() {
        let x = a.interval(i).unwrap();
        let y = b.interval(i).unwrap();
        assert_eq!(x.is_point,y.is_point);
        assert_eq!(x.start.compare(y.start).unwrap(),Equal);
        assert_eq!(x.end.compare(y.end).unwrap(),Equal);
    }
}

#[test]
fn quartic_projection_matches_the_direct_frame_in_both_directions() {
    let reversed = Frame::from_integers([5,0],[-2,0]);
    let moved = cap().project_onto_line(X).unwrap().reframe(reversed)
        .expect("同一直线反向换帧须保留高次端点");
    equivalent(&moved,&cap().project_onto_line(reversed).unwrap());
    let row = moved.extent().unwrap();
    assert_eq!(row.start.compare_integer(-1).unwrap(),Greater);
    assert_eq!(row.start.compare_integer(0).unwrap(),Less);
    let original = moved.reframe(X).unwrap();
    drop(moved);
    equivalent(&original,&cap().project_onto_line(X).unwrap());
}

#[test]
fn vertical_reversal_keeps_points_and_gaps_and_is_independent_of_inputs() {
    let old = Frame::from_integers([5,0],[0,1]);
    let lower = disks(&[(0,0),(0,10),(0,20)],2).project_onto_line(old).unwrap();
    let upper = disks(&[(0,2),(0,10),(0,18)],2).project_onto_line(old).unwrap();
    // 原闭交为 {1}、[9,11]、{19}，目标 s=(21−t)/2。
    let hits = lower.intersect(&upper).unwrap();
    let frame = Frame::from_integers([5,21],[0,-2]);
    let image = hits.reframe(frame).unwrap();
    drop(hits);
    let expected = lower.reframe(frame).unwrap().intersect(&upper.reframe(frame).unwrap()).unwrap();
    drop((lower,upper));
    equivalent(&image,&expected);
    assert_eq!(image.gap_count(),2);
    for (i,[a,b]) in [[1,1],[5,6],[10,10]].into_iter().enumerate() {
        let row = image.interval(i).unwrap();
        assert_eq!(row.is_point,a==b);
        assert_eq!(row.start.compare_integer(a).unwrap(),Equal);
        assert_eq!(row.end.compare_integer(b).unwrap(),Equal);
    }
    assert_eq!(image.compare_gap_nm(&expected,0).unwrap(),Some(Equal));
    let owner = image.measure_length(16).unwrap();
    drop(image);
    let length = owner.length().unwrap();
    assert_eq!(length.lower_numerator,length.upper_numerator);
    let v = length.lower_numerator.iter().rev().fold(0u128,|n,&w|n.checked_mul(1<<32).unwrap()+u128::from(w));
    assert_eq!(v,2u128<<length.fraction_bits);
}

#[test]
fn rational_slanted_frame_and_aliasing_old_frame_words() {
    let from = Frame::from_integers([0,0],[3,4]);
    let source = disks(&[(0,0),(12,16)],10);
    let old = source.project_onto_line(from).unwrap();
    let state = CancellationState::new();
    let (identity,cost) = old.reframe_with_cost(old.frame().unwrap().as_frame(),state.token()).unwrap();
    assert_eq!(cost.borrowed_bytes,old.allocation_bytes()+core::mem::size_of_val(&old) as u64
        +state.token().borrowed_state_bytes() as u64);
    assert_eq!(cost.projected_edge_count,0);
    assert_eq!(cost.result_allocation_bytes,identity.allocation_bytes());
    equivalent(&identity,&old);
    let moved = {
        let denominator = [5];
        let dir = [rational(&[3],&denominator),rational(&[4],&denominator)];
        let target = Frame::from_limbs([rational(&[3],&[1]),rational(&[4],&[1])],dir);
        let output = old.reframe(target).unwrap();
        equivalent(&output,&source.project_onto_line(target).unwrap());
        output
    };
    drop((source,old));
    assert_eq!(moved.frame().unwrap().direction[1].denominator_limbs(),&[5]);
    let gap = moved.gap(0).unwrap();
    assert_eq!(gap.start.compare_integer(0).unwrap(),Equal);
    assert_eq!(gap.end.compare_integer(10).unwrap(),Equal);
    equivalent(&identity,&moved.reframe(from).unwrap());
}

#[test]
fn a_tiny_departure_or_noncanonical_direction_is_invalid_even_when_empty() {
    let z = rational(&[],&[1]);
    let one = rational(&[1],&[1]);
    let tiny = rational(&[1],&[0,0,0,16]);
    let state = CancellationState::new();
    state.request_cancel();
    for source in [disks(&[],2),cap()] {
        let image = source.project_onto_line(X).unwrap();
        for frame in [
            Frame::from_limbs([z,tiny],[one,z]),Frame::from_limbs([z,z],[one,tiny]),
            Frame::from_integers([0,0],[0,0]),Frame::from_limbs([z,z],[rational(&[2],&[2]),z]),
        ] {
            let e = image.reframe(frame).err().unwrap();
            assert_eq!((e.code,e.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
            let e = image.reframe_with_cancel(frame,state.token()).err().unwrap();
            assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
        }
        let empty_or_cap = image.reframe(Frame::from_integers([8,0],[-1,0])).unwrap();
        assert_eq!(empty_or_cap.is_empty(),image.is_empty());
        assert_eq!(empty_or_cap.frame().unwrap().origin[0].numerator_limbs(),&[8]);
    }
}
