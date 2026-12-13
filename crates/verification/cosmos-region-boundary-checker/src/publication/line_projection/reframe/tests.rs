use super::{
    entry::{borrowed, control, execute},
    super::{LineProjectionFrame as Frame, PublishedLineProjection as Projection, project_published_region,
        tests::{AXIS, CANCEL, area, clean, rectangle}},
};
use crate::region_boolean::{DirectedFragment, WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_runtime::ResourceLedger;

fn sample() -> Projection {
    let a = rectangle([1, 0, 3, 1]);
    let b = rectangle([8, 0, 11, 1]);
    project_published_region(&area(&[&a, &b]), AXIS, CANCEL, 0).unwrap().0
}

fn ledger(
    source: &Projection, target: Frame<'_>, token: CancellationToken<'_>, limit: u64,
) -> ResourceLedger {
    ResourceLedger::new(borrowed(source, target, token).unwrap(), control().unwrap(), limit, WORKING_SET_LIMIT).unwrap()
}

#[test]
fn a_target_can_borrow_its_origin_from_an_old_endpoint_and_its_direction_from_the_old_frame() {
    let a = sample();
    let view = a.frame().unwrap();
    let target = Frame::from_limbs(
        [a.interval(1).unwrap().end.center().into(), view.origin[1].into()],
        view.direction.map(Into::into),
    );
    let state = CancellationState::new();
    let token = state.token();
    let (result, cost) = a.reframe_with_cost(target, token).unwrap();
    assert_eq!(cost.borrowed_bytes, a.allocation_bytes() + core::mem::size_of::<Projection>() as u64
        + token.borrowed_state_bytes() as u64);
    assert!(result.interval(1).unwrap().end.center().numerator_limbs().is_empty());
    let peak = cost.peak_controlled_bytes;
    println!("换帧内测峰值 {peak}");
    let tight = ledger(&a, target, token, peak - 1);
    let error = execute(&a, target, &tight, token, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    clean(&tight);
    let exact = ledger(&a, target, token, peak);
    let result = execute(&a, target, &exact, token, |_| {}, || { state.request_cancel(); });
    let error = result.err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    clean(&exact);
}

fn reject(a: &Projection, target: Frame<'_>, corrupt: impl FnOnce(&mut [u32])) {
    let attempt = ledger(a, target, CANCEL, WORKING_SET_LIMIT);
    let result = execute(a, target, &attempt, CANCEL, corrupt, || panic!("换帧错误不应进入提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);
}

#[test]
fn the_frozen_frame_endpoint_flags_and_reversed_order_are_checked() {
    let a = sample();
    let target = Frame::from_integers([0, 0], [-1, 0]);
    reject(&a, target, |words| {
        let frame = words[0] as usize;
        assert_eq!(words[frame + 11], 1);
        words[frame + 11] = 2;
    });
    reject(&a, target, |words| {
        let first = words[1] as usize;
        assert_eq!(words[first + 5], 11);
        words[first + 5] = 10;
    });
    reject(&a, target, |words| {
        let first = words[1] as usize;
        assert_eq!(words[first], 0);
        words[first] = 1;
    });
    reject(&a, target, |words| {
        let (first, second) = (words[1] as usize, words[2] as usize);
        assert_eq!(second - first, words.len() - second);
        let (l, r) = words.split_at_mut(second);
        l[first..].swap_with_slice(r);
    });
}

#[test]
fn a_flipped_root_branch_fails_the_world_coordinate_check() {
    let disk = [[[5, 0], [-5, 0]], [[-5, 0], [5, 0]]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center: [0, 0], direction: Counterclockwise,
    });
    let tilt = Frame::from_integers([0, 0], [1, 1]);
    let image = project_published_region(&area(&[&disk]), tilt, CANCEL, 0).unwrap().0;
    reject(&image, Frame::from_integers([0, 0], [-1, -1]), |words| {
        let first = words[1] as usize;
        assert_eq!(words[first + 1], 1);
        words[first + 1] = 2;
    });
}
