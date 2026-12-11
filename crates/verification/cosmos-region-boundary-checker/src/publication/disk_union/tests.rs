use super::{contours, entry::{control, execute}, matching, publish_disk_union, sparse};
use crate::{Disk, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::ResourceLedger;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn ledger(input: &[Disk], limit: u64) -> ResourceLedger {
    ResourceLedger::new(size_of_val(input) as u64, control(0).unwrap(), limit, limit).unwrap()
}

#[test]
fn disk_union_frozen_payload_and_commit_failures_are_atomic() {
    let input = [disk(0, 0, 5), disk(3, 0, 7)];
    let normal = ledger(&input, WORKING_SET_LIMIT);
    let matching = matching::prove(&input, 2, &normal, TOKEN).unwrap().unwrap();
    // 交换两条 CCW 弧的端点会从并集改为透镜。目录、载体和闭游走仍合法。
    let result = sparse::prepare(&input, &matching, &normal, TOKEN, |words| {
        for slot in [2, 3] {
            let start = words[slot] as usize;
            words.swap(start, start + 1);
        }
    });
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    drop(matching);
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();

    let normal = ledger(&input, WORKING_SET_LIMIT);
    let state = CancellationState::new();
    let error = execute(&input, &normal, state.token(), || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);

    let limit = control(0).unwrap() + size_of_val(&input) as u64;
    let tight = ledger(&input, limit);
    let error = execute(&input, &tight, TOKEN, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!(tight.snapshot().used, tight.snapshot().exit);
    assert_eq!(tight.snapshot().pending, 0);
}

#[test]
fn disk_union_checks_original_sources_and_marks_validation_cancel() {
    let input = [disk(10, 3, 9), disk(10, 3, 3)];
    let normal = ledger(&input, WORKING_SET_LIMIT);
    let error = matching::prove_with(&input, 2, &normal, TOKEN, || {}, |_| [1, 1]).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();

    let normal = ledger(&input, WORKING_SET_LIMIT);
    let state = CancellationState::new();
    let error = matching::prove_with(&input, 2, &normal, state.token(), || {}, |source| {
        state.request_cancel();
        source
    }).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::CandidateValidation)));
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();

    // 两个闭盒不重叠，取消由枚举器自身受理，业务回调不会执行。
    let separate = [disk(0, 0, 5), disk(100, 100, 7)];
    let normal = ledger(&separate, WORKING_SET_LIMIT);
    let state = CancellationState::new();
    let error = matching::prove_with(&separate, 2, &normal, state.token(), || state.request_cancel(),
        |_| panic!("闭盒分离时不应进入来源回调")).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::CandidateValidation)));
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();

    let normal = ledger(&input, WORKING_SET_LIMIT);
    let matching = matching::prove(&input, 2, &normal, TOKEN).unwrap().unwrap();
    // 载体中心和两个锚点一同右移 1 nm，保持完整圆及规范编号，仍须拒绝错误来源。
    let error = sparse::prepare(&input, &matching, &normal, TOKEN, |words| {
        for slot in [0, 1] {
            let start = words[slot] as usize;
            words[start + 4] += 2;
        }
        for slot in [2, 3] {
            let start = words[slot] as usize;
            words[start + 10] += 1;
        }
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    drop(matching);
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();

    let normal = ledger(&input, WORKING_SET_LIMIT);
    let error = contours::prepare_with(&input, 2, &normal, TOKEN, |source| {
        disk(source.center.x() + 1, source.center.y(), source.diameter_nm)
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!(normal.snapshot().used, normal.snapshot().exit);
    assert_eq!(normal.snapshot().pending, 0);
    normal.seal().unwrap();
}

#[test]
fn disk_union_sparse_and_nonzero_publish_the_same_canonical_payload() {
    let cases = [
        [disk(0, 0, 5), disk(3, 0, 7), disk(4, 12, 2), disk(4, 12, 7)],
        [disk(6, 7, 11), disk(3, 1, 9), disk(-6, 4, 2), disk(-6, 4, 2)],
        [disk(222_964_282, 492_783_740, 6_400_000), disk(221_035_167, 490_854_626, 6_200_000),
            disk(142_351_110, 491_000_112, 2_100_000), disk(143_351_210, 491_000_113, 2_200_000)],
    ];
    for input in cases {
        let fast = publish_disk_union(&input, TOKEN, 0).unwrap();
        let normal = ledger(&input, WORKING_SET_LIMIT);
        let general = contours::prepare(&input, input.len(), &normal, TOKEN).unwrap().finish(TOKEN).unwrap();
        assert_eq!(fast.payload().words, general.payload().words, "同一材料的冻结规范记录不同");
        let reversed = input.into_iter().rev().collect::<Vec<_>>();
        assert_eq!(fast.payload().words, publish_disk_union(&reversed, TOKEN, 0).unwrap().payload().words);
    }
}
