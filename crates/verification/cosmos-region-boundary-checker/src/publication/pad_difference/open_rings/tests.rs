use super::{super::plan::Plan, prepare};
use crate::{Disk, PublishedRegion, publish_disk_union};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::ResourceLedger;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn disks(items: [(i32, i32, u32); 2]) -> PublishedRegion {
    let input = items.map(|(x, y, diameter_nm)| Disk {
        center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm,
    });
    publish_disk_union(&input, TOKEN, 0).unwrap()
}

#[test]
fn open_rings_rejects_forged_outer_point_and_observes_cancel_after_write() {
    let pad = disks([(0, 0, 12), (20, 0, 2)]);
    let drill = disks([(0, 2, 4), (4, 0, 6)]);
    let ledger = ResourceLedger::new(65_536, 65_536, 4_194_304, 4_194_304).unwrap();
    let plan = Plan::certify([&pad, &drill], &ledger, TOKEN).unwrap().unwrap();
    let scope = plan.local().unwrap();
    let expected = ledger.snapshot().used;
    let error = prepare(&scope, &plan.layers, TOKEN, |words| {
        // O+ 在该偏心例中是词典序末点。只改变其有理 x，保持规范编码及先后。
        // 该点仍在正确轴侧，但已不属于原双圆。
        let row = words[3] as usize;
        assert_eq!(words[row..row + 6], [0, 1, 1, 1, 43, 8]);
        words[row + 4] = 45;
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (expected, 0));

    let state = CancellationState::new();
    let error = prepare(&scope, &plan.layers, state.token(), |_| state.request_cancel()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (expected, 0));
    drop(prepare(&scope, &plan.layers, TOKEN, |_| {}).unwrap().unwrap());
    let actual = ledger.snapshot();
    drop(plan);
    ledger.seal().unwrap();

    let tight = ResourceLedger::new(actual.borrowed, actual.exit, actual.high_water - 1, actual.limit).unwrap();
    let plan = Plan::certify([&pad, &drill], &tight, TOKEN).unwrap().unwrap();
    let expected = tight.snapshot().used;
    let error = prepare(&plan.local().unwrap(), &plan.layers, TOKEN, |_| {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().used, tight.snapshot().pending), (expected, 0));
    drop(plan);
    tight.seal().unwrap();
}
