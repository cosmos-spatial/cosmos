use super::*;
use cosmos_api::{MeasureInterval, MeasureUnit, WireLength};

fn small(row: MeasureInterval<'_>, bits: u32) -> (u128,u128,u64) {
    assert_eq!(row.requested_width_bits,bits);
    assert!(matches!(row.unit,MeasureUnit::Nanometre));
    let [lo,hi] = [row.lower_numerator,row.upper_numerator].map(|limbs| limbs.iter().rev()
        .fold(0u128,|n,&v| n.checked_mul(1 << 32).unwrap()+u128::from(v)));
    let f = row.fraction_bits;
    assert!((u64::from(bits)..=112).contains(&f));
    assert!(lo <= hi && hi-lo <= 1u128 << (f-u64::from(bits)));
    (lo,hi,f)
}

#[test]
fn length_of_a_clipped_disk_encloses_both_sides_of_the_quartic_root() {
    let length: WireLength = cap().project_onto_line(Frame::from_integers([0,0],[1,0])).unwrap()
        .measure_length(24).expect("应能从四次投影端点量取实际纳米长度");
    let (lo,hi,f) = small(length.length().unwrap(),24);
    // L=2√(23+16√2)。在 x≥10·2^112 上，(x²−92·2^224)²−8192·2^448 严格递增。
    // 代入下列整数得负，代入其后继得正。故该整数为 floor(L·2^112)。
    let floor = 70145925863876109573005755474114348u128 >> (112-f);
    assert!(lo <= floor && hi > floor);
}

#[test]
fn changing_the_frame_preserves_occupied_length_and_skips_the_gap() {
    // 沿 (3,4) 的物理中心为 0、10、20.8、1。四个半宽 5 的闭段占用 [-5,15] 与 [15.8,25.8]。
    let r = disks(&[(0,0),(14,2),(28,5),(7,-4)],10);
    let state = CancellationState::new();
    for (o,d) in [([0,0],[3,4]),([22,-3],[-6,-8]),([-8,23],[9,12])] {
        let image = r.project_onto_line(Frame::from_integers(o,d)).unwrap();
        assert_eq!(image.gap_count(),1);
        let (length,cost) = image.measure_length_with_cost(24,state.token()).unwrap();
        assert_eq!(cost.edge_count,2);
        assert_eq!(cost.full_circle_walk_count,0);
        assert_eq!(cost.result_allocation_bytes,length.allocation_bytes());
        assert_eq!(cost.borrowed_bytes,image.allocation_bytes()+core::mem::size_of_val(&image) as u64
            +state.token().borrowed_state_bytes() as u64);
        drop(image);
        let (lo,hi,f) = small(length.length().unwrap(),24);
        assert!(lo <= 30u128<<f && hi >= 30u128<<f);
    }
}

#[test]
fn tiny_direction_needs_refinement_and_preserves_the_exact_disk_width() {
    let zero = rational(&[],&[1]);
    let tiny = rational(&[1],&[0,0,0,16]);
    let frame = Frame::from_limbs([zero;2],[tiny,zero]);
    let image = disks(&[(0,0)],10).project_onto_line(frame).unwrap();
    let (length,cost) = image.measure_length_with_cost(32,CancellationToken::empty()).unwrap();
    assert!(cost.refinement_rounds > 1);
    let result = length.length().unwrap();
    assert!(result.fraction_bits > 384);
    let words = usize::try_from(result.fraction_bits / 32).unwrap();
    let mut expected = vec![0;words];
    let high = 10u64 << (result.fraction_bits % 32);
    expected.push(high as u32);
    if high >> 32 != 0 { expected.push((high >> 32) as u32); }
    assert_eq!(result.lower_numerator,expected);
    assert_eq!(result.upper_numerator,expected);
}

#[test]
fn empty_is_exact_zero_and_precancelled_calls_publish_nothing() {
    let image = disks(&[],2).project_onto_line(Frame::from_integers([7,0],[3,4])).unwrap();
    let (length,cost) = image.measure_length_with_cost(48,CancellationToken::empty()).unwrap();
    assert_eq!(cost.edge_count,0);
    let (lo,hi,_) = small(length.length().unwrap(),48);
    assert_eq!((lo,hi),(0,0));
    let state = CancellationState::new();
    state.request_cancel();
    let e = image.measure_length_with_cancel(32,state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
