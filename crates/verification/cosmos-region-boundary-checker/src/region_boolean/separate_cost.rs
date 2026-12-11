use super::{PublishedRegion, TOKEN, release, rect};
use crate::{Disk, boolean_published_regions, publish_disk_union};
use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_intersection::MaterialBooleanOperation::Union;
use cosmos_pointset_checker::{Point, RawPoint32};
use std::{hint::black_box, time::Instant};

#[test]
fn separate_union_final_cancel_keeps_commit_stage_and_reclaims_ledger() {
    use super::super::{Execution, LineArc, pair_ledger, path, run_selected};
    let first = release(rect(-20, -30, -10, -10));
    let disks: Vec<_> = (0..64).map(|i| Disk {
        center: Point::try_from_i32(RawPoint32::new(10 + 4 * i, 5)).unwrap(),
        diameter_nm: 2,
    }).collect();
    let second = publish_disk_union(&disks, TOKEN, 0).unwrap();
    let inputs = [&first, &second];
    let fixed = path::fixed_control(Union, LineArc).unwrap();
    let admit = || pair_ledger(&first, &second, fixed).unwrap();
    let witness = admit();
    let execute = Execution { ledger: &witness, cancel: TOKEN, domain: LineArc };
    let mut hit = false;
    let prepared = path::Request { inputs, operation: Union }.prepare_with(&execute, true, |strategy, _| {
        assert!(matches!(strategy, path::Strategy::Separate));
        hit = true;
    }).unwrap();
    assert!(hit, "必须达到真实选择门槛并使用严格分离路径");
    drop(prepared);
    witness.seal().unwrap();

    let account = admit();
    let state = CancellationState::new();
    let failure = run_selected(inputs, Union, LineArc, &account, state.token(), true, || {
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((failure.code, failure.stage, failure.input_index),
        (ErrorCode::Cancelled, Some(ErrorStage::Commit), None));
    let after = account.snapshot();
    assert_eq!((after.used, after.pending), (after.exit, 0));
    assert_eq!(after.state, cosmos_runtime::LedgerState::Sealed);

    let failure = boolean_published_regions(&first, &second, Union, state.token()).err().unwrap();
    assert_eq!((failure.code, failure.stage, failure.input_index),
        (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));

    // 直接在专用路由的规模准入处受理，来源证明尚未启动。
    let probe = admit();
    let failure = crate::publication::separate::prepare(inputs, &probe, state.token(), |_| {
        panic!("进入分离资格前已取消");
    }).err().unwrap();
    assert_eq!((failure.code, failure.stage, failure.input_index),
        (ErrorCode::Cancelled, Some(ErrorStage::ResourceAdmission), None));
    let after = probe.snapshot();
    assert_eq!((after.used, after.pending), (after.exit, 0));
    probe.seal().unwrap();
}

#[test]
#[ignore = "小输入及资格不足输入的限时性能对照"]
fn separate_union_fallback_cost() {
    let first = release(rect(0, 0, 10, 10));
    let second = release(rect(-20, -30, -10, -10));
    let disks: Vec<_> = (0..64).map(|i| Disk {
        center: Point::try_from_i32(RawPoint32::new(10 + 4 * i, 5)).unwrap(),
        diameter_nm: 2,
    }).collect();
    let overlapping = publish_disk_union(&disks, TOKEN, 0).unwrap();
    for (name, inputs, repeat) in [("小批", [&first, &second], 80), ("大批且盒重叠", [&first, &overlapping], 8)] {
        let run = |enabled: bool| {
            if enabled {
                boolean_published_regions(inputs[0], inputs[1], Union, TOKEN).unwrap()
            } else {
                use super::super::{LineArc, pair_ledger, path, run};
                let ledger = pair_ledger(inputs[0], inputs[1], path::fixed_control(Union, LineArc).unwrap()).unwrap();
                run(inputs, Union, LineArc, &ledger, TOKEN, || {}).unwrap()
            }
        };
        let shape = |region: &PublishedRegion| [region.point_count(), region.edge_count(), region.walk_count(), region.component_count()];
        assert_eq!(shape(&run(true)), shape(&run(false)));
        let mut samples = [[0u128; 5]; 2];
        for round in 0..5 {
            for kind in [round % 2, 1 - round % 2] {
                let begin = Instant::now();
                for _ in 0..repeat {
                    drop(black_box(run(kind == 1)));
                }
                samples[kind][round] = begin.elapsed().as_nanos() / repeat;
            }
        }
        let medians = samples.map(|mut values| { values.sort_unstable(); values[2] });
        println!("{name} 每轮 {repeat} 次，通用/正常入口中位 {medians:?} ns，原始 {samples:?}");
    }
}
