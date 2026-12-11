use super::*;
use cosmos_foundation::CancellationState;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn point([x, y]: [i32; 2]) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

#[test]
fn raw_contour_location_budget_and_commit_release_index() {
    let ring = [[0, 0], [10, 0], [10, 10], [0, 10]].map(point);
    let contours = [&ring[..]];
    let points = [[5, 0], [2, 2], [5, 0], [12, 4]].map(point);
    let count = validate(&contours, TOKEN).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let make = |limit| admission(&contours, &points, 0, limit, token).unwrap();
    let closed = |ledger: &ResourceLedger| {
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.state, LedgerState::Sealed);
        assert_eq!(snapshot.pending, 0);
        assert_eq!(snapshot.used, snapshot.exit);
    };
    let admitted = make(WORKING_SET_LIMIT);
    let answer = run(&contours, count, FillRule::NonZero, &points, &admitted, token, || {}).unwrap();
    use RegionPointLocation::{Boundary, Exterior, Interior};
    assert!(answer.iter().eq([Boundary, Interior, Boundary, Exterior]));
    let peak = answer.cost().peak_controlled_bytes;
    assert_eq!(admitted.ledger.snapshot().state, LedgerState::ClosedWithResult);
    let admitted = make(peak - 1);
    let error = run(&contours, count, FillRule::NonZero, &points, &admitted, token,
        || panic!("预算拒绝后不允许进入提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    closed(&admitted.ledger);

    let admitted = make(peak);
    let error = run(&contours, count, FillRule::NonZero, &points, &admitted, token, || {
        let snapshot = admitted.ledger.snapshot();
        assert_eq!(snapshot.used - snapshot.exit, answer.cost().result_allocation_bytes);
        assert_eq!(snapshot.pending, 0);
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    closed(&admitted.ledger);
}

#[test]
fn raw_contour_location_preparation_peak_counts_address_table_and_unique_points() {
    let vertices = [[0, 0], [8, 0], [8, 8], [0, 8], [2, 2], [6, 2], [6, 6], [2, 6]].map(point);
    let contours: [&[Point]; 12] = core::array::from_fn(|i| [&vertices[2..6], &vertices[..4], &vertices[4..]][i % 3]);
    let count = validate(&contours, TOKEN).unwrap();
    assert_eq!(count, 48);
    let make = |limit, token| admission(&contours, &[], 0, limit, token);
    let admitted = make(WORKING_SET_LIMIT, TOKEN).unwrap();
    let storage = (core::mem::size_of_val(&contours) + core::mem::size_of_val(&vertices)) as u64;
    let fixed = admitted.ledger.snapshot().exit;
    let table = cosmos_memory::typed_scratch_allocation_bytes::<[usize; 2]>(contours.len()).unwrap();
    let table_peak = storage + fixed + table;
    // 即使查询为空，乱序借用所需的地址表峰值仍进入成功结果。
    let empty = run(&contours, count, FillRule::EvenOdd, &[], &admitted, TOKEN, || {}).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.cost().borrowed_bytes, storage);
    assert_eq!(empty.cost().peak_controlled_bytes, table_peak);
    assert_eq!(admitted.ledger.snapshot().state, LedgerState::ClosedWithResult);
    assert!(table_peak < fixed + (core::mem::size_of_val(&contours) + size_of::<Point>() * count) as u64);

    // 此限额放不下借用和地址表的并存峰值，仍能用固定槽求真实并集。
    let tight = make(table_peak - 1, TOKEN).unwrap();
    assert_eq!(tight.preparation_peak, fixed + storage);
    let empty = run(&contours, count, FillRule::EvenOdd, &[], &tight, TOKEN, || {}).unwrap();
    assert!(empty.is_empty());
    assert!(empty.cost().peak_controlled_bytes < table_peak);
    assert_eq!(make(fixed + storage - 1, TOKEN).err().unwrap().code, ErrorCode::BudgetExceeded);

    let mut ordered: [&[Point]; 12] =
        core::array::from_fn(|i| [&vertices[..4], &vertices[2..6], &vertices[4..]][i / 4]);
    for _ in 0..2 {
        let monotone = admission(&ordered, &[], 0, fixed + storage, TOKEN).unwrap();
        assert_eq!(monotone.ledger.snapshot().borrowed, storage);
        assert_eq!(monotone.preparation_peak, fixed + storage);
        ordered.reverse();
    }

    let state = CancellationState::new();
    state.request_cancel();
    let error = make(table_peak, state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::ResourceAdmission)));
}

#[test]
fn raw_contour_location_fixed_address_batches_merge_gaps_and_repeated_starts() {
    const STARTS: usize = 25;
    let vertices: [Point; 4 * STARTS] = core::array::from_fn(|i| point([i as i32, i as i32 % 3]));
    let contours: [&[Point]; STARTS * 2] = core::array::from_fn(|i| {
        let start = 4 * ((i * 7) % STARTS);
        let length = if i < STARTS { 2 } else { 3 };
        &vertices[start..start + length]
    });
    // 查询跨第一处间隙，其他轮廓间隙仍不计入借用。
    let queries = &vertices[1..5];
    let storage = (core::mem::size_of_val(&contours) + (STARTS * 3 + 1) * size_of::<Point>()) as u64;
    let ample = admission(&contours, queries, 0, WORKING_SET_LIMIT, TOKEN).unwrap();
    assert_eq!(ample.ledger.snapshot().borrowed, storage);
    let fixed = ample.ledger.snapshot().exit;
    let tight = admission(&contours, queries, 0, fixed + storage, TOKEN).unwrap();
    assert_eq!(tight.ledger.snapshot().borrowed, storage);
    assert_eq!(tight.preparation_peak, fixed + storage);
    assert_eq!(admission(&contours, queries, 0, fixed + storage - 1, TOKEN).err().unwrap().code,
        ErrorCode::BudgetExceeded);
}
