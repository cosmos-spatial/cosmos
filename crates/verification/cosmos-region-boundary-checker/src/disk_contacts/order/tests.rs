use super::*;
use crate::{disk_contacts::count, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_pointset_checker::{Point, RawPoint32};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

#[test]
fn disk_endpoint_orders_match_comparison_and_independent_ranks_above_cutoff() {
    let patterns = [
        disk(-1_000_000_000, 1_000_000_000, u32::MAX),
        disk(1_000_000_000, -1_000_000_000, u32::MAX),
        disk(731, -241, 7), disk(-5, 5, 5), disk(0, 0, 5),
        disk(5, -5, 5), disk(0, 0, 0), disk(-935, 891, 24),
    ];
    let original: Vec<_> = patterns.into_iter().cycle().take(650)
        .chain((0..107).map(|i| disk(321 * i - 15_031, 2_467 - 53 * i, 9 + i as u32)))
        .collect();
    let nonempty = original.iter().filter(|d| d.diameter_nm != 0).count();
    assert!(nonempty * 2 >= radix::MIN_ENDPOINTS);
    let ledger = ResourceLedger::new(0, 100_000, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let mut orders = Orders::build(&original, nonempty, &ledger, TOKEN).unwrap();
    assert!(orders.tree.as_slice().iter().any(|&word| word != 0), "必须实际进入复用树暂存的排序");
    let (x, y) = orders.ends();
    let source: Vec<_> = original.iter().enumerate().filter_map(|(i, d)| (d.diameter_nm != 0).then_some(i)).collect();
    assert_eq!(orders.source(), source);
    for (axis, actual) in [x, y].into_iter().enumerate() {
        let mut reference: Vec<_> = (0..2 * nonempty).collect();
        sort_by_comparison(&original, &source, axis, &mut reference, TOKEN).unwrap();
        assert_eq!(actual, reference, "两种端点排序在轴 {axis} 不同");
    }
    let mut ranks = vec![0; 2 * nonempty];
    for (i, &end) in y.iter().enumerate() {
        ranks[end] = i + 1;
    }
    assert_eq!(orders.y_ranks(), ranks);
    let expected = count::expected(&original, &orders, &ledger, TOKEN).unwrap();
    let actual = orders.visit(TOKEN, |_, _| Ok(())).unwrap();
    assert_eq!(actual as u64, expected.as_slice().iter().sum::<u64>());
}

#[test]
fn disk_endpoint_radix_pass_checks_cancellation() {
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    let input = vec![disk(0, 0, 1); radix::MIN_ENDPOINTS / 2];
    let source: Vec<_> = (0..input.len()).collect();
    let count = 2 * source.len();
    let mut keys = vec![0; count];
    let mut formal = vec![usize::MAX; count];
    let mut alternate = vec![0; count];
    let mut histogram = vec![0; radix::BUCKETS];
    let error = radix::sort(&input, &source, 0, &mut formal, &mut keys, &mut alternate, &mut histogram,
        cancelled.token()).unwrap_err();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert!(formal.iter().all(|&end| end == usize::MAX));
}
