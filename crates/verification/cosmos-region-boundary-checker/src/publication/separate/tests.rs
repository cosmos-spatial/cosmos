use super::{bounds, control_bytes, entry::prepare_pair};
use crate::{Disk, PublishedRegion, boolean_published_regions, publish_disk_union, union_published_segments,
    region_boolean::{DirectedFragment, WORKING_SET_LIMIT, publish_integer_contours}};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::MaterialBooleanOperation::{Intersection, Union};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::ResourceLedger;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn rectangle(x: i32, y: i32, u: i32, v: i32) -> PublishedRegion {
    let fragments = polygon([[x, y], [u, y], [u, v], [x, v]]);
    publish_integer_contours(&[&fragments], None, TOKEN, 0).unwrap()
}

fn polygon<const N: usize>(vertices: [[i32; 2]; N]) -> [DirectedFragment; N] {
    core::array::from_fn(|i| DirectedFragment::Segment { start: vertices[i], end: vertices[(i + 1) % N] })
}

fn ledger(inputs: [&PublishedRegion; 2], room: u64) -> ResourceLedger {
    let borrowed = inputs.into_iter().map(|source| source.borrowed_bytes().unwrap()).sum::<u64>();
    let control = control_bytes().unwrap();
    let limit = (borrowed + control).saturating_add(room).min(WORKING_SET_LIMIT);
    ResourceLedger::new(borrowed, control, limit, limit).unwrap()
}

fn direct(inputs: [&PublishedRegion; 2]) -> PublishedRegion {
    let account = ledger(inputs, WORKING_SET_LIMIT);
    prepare_pair(inputs, &account, TOKEN, |_| {}).unwrap().unwrap().finish(TOKEN).unwrap()
}

#[test]
fn separate_union_matches_general_for_collinear_carriers_and_tangent_circles() {
    let first = rectangle(1, -40, 10, -33);
    let second = rectangle(1, -25, 10, -18);
    let reference = boolean_published_regions(&first, &second, Union, TOKEN).unwrap();
    assert_eq!(direct([&first, &second]).payload().words, reference.payload().words);
    assert_eq!(direct([&second, &first]).payload().words, reference.payload().words);

    let disk = |x, y, diameter_nm| Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm };
    let touching = publish_disk_union(&[disk(20, 30, 4), disk(24, 30, 4)], TOKEN, 0).unwrap();
    let reference = boolean_published_regions(&touching, &first, Union, TOKEN).unwrap();
    assert_eq!(direct([&touching, &first]).payload().words, reference.payload().words);
}

#[test]
fn separate_union_wide_line_end_falls_back_from_normal_line_arc_union() {
    let first = polygon([[0, 0], [997_000_003, 850_000_003], [0, 1_000_000_000]]);
    let second = polygon([[0, 800_000_003], [1_000_000_000, 1], [1_000_000_000, 1_000_000_000]]);
    let first = publish_integer_contours(&[&first], None, TOKEN, 0).unwrap();
    let second = publish_integer_contours(&[&second], None, TOKEN, 0).unwrap();
    let wide = boolean_published_regions(&first, &second, Intersection, TOKEN).unwrap();
    assert!((0..wide.point_count()).flat_map(|i| wide.point(i).unwrap().0)
        .any(|axis| axis.radical().is_none() && axis.center().numerator_limbs().len() > 2));

    let rings: Vec<_> = (0..32).map(|i| {
        let x = -10_000 + 10*i;
        polygon([[x, -10], [x + 3, -10], [x + 3, -7], [x, -7]])
    }).collect();
    let refs: Vec<&[DirectedFragment]> = rings.iter().map(|ring| &ring[..]).collect();
    let bulk = publish_integer_contours(&refs, None, TOKEN, 0).unwrap();
    assert!(bulk.edge_count() + wide.edge_count() >= 128);
    let inputs = [&wide, &bulk];
    let account = ledger(inputs, WORKING_SET_LIMIT);
    assert!(super::prepare(inputs, &account, TOKEN, |_| panic!("超限外包不应产生载荷")).unwrap().is_none());
    account.seal().unwrap();
    let public = boolean_published_regions(&wide, &bulk, Union, TOKEN).unwrap();
    let general = union_published_segments(&wide, &bulk, TOKEN).unwrap();
    assert_eq!(public.payload().words, general.payload().words);
}

#[test]
fn separate_union_rejects_bad_enclosure_and_frozen_source_and_recovers_ledger() {
    let a = rectangle(-50, -40, -11, -6);
    let b = rectangle(3, 5, 13, 18);
    let inputs = [&a, &b];
    // 候选的移位载荷仍有合法分数，实际原坐标已改变。
    let account = ledger(inputs, WORKING_SET_LIMIT);
    let result = prepare_pair(inputs, &account, TOKEN, |words| {
        let point = words[0] as usize;
        words[point + 4] += 1;
    });
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_eq!((account.snapshot().used, account.snapshot().pending), (account.snapshot().exit, 0));
    account.seal().unwrap();

    let account = ledger(inputs, WORKING_SET_LIMIT);
    let result = prepare_pair(inputs, &account, TOKEN, |words| {
        let edge = words[8] as usize;
        words.swap(edge, edge + 1);
    });
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_eq!((account.snapshot().used, account.snapshot().pending), (account.snapshot().exit, 0));
    account.seal().unwrap();

    let account = ledger(inputs, WORKING_SET_LIMIT);
    let state = CancellationState::new();
    let error = prepare_pair(inputs, &account, state.token(), |_| state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::CandidateValidation)));
    assert_eq!((account.snapshot().used, account.snapshot().pending), (account.snapshot().exit, 0));
    account.seal().unwrap();

    let tight = ledger(inputs, 0);
    let error = prepare_pair(inputs, &tight, TOKEN, |_| {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().used, tight.snapshot().pending), (tight.snapshot().exit, 0));
    tight.seal().unwrap();

    assert!(bounds::test_bad_enclosure(&a, TOKEN).is_err());
}
