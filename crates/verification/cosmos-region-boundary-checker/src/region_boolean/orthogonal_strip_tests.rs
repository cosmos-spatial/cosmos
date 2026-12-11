use super::{InputDomain::LineArc, Intersection, TOKEN, WORKING_SET_LIMIT, borrowed_bytes, control_bytes,
    expect_walks, integral, polygon, rect, release, run};
use crate::{PublishedRegion, boolean_published_regions, event_merge_support::{Spec, fragments},
    publication::{cross_profile, orthogonal_strips, window}, publish_raw_directed_region};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ContourClosure::Closed, ContourInput};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn publish<const N: usize>(specs: [Spec; N], ends: &[usize]) -> PublishedRegion {
    fragments(specs, |edges| {
        let mut start = 0;
        let contours = ends.iter().map(|&end| {
            let fragments = &edges[start..end];
            start = end;
            ContourInput { fragments, closure: Closed }
        }).collect::<Vec<_>>();
        assert_eq!(start, N);
        publish_raw_directed_region(&contours, TOKEN).unwrap()
    })
}

fn stepped_plate() -> PublishedRegion {
    let outline = polygon([[0, 0], [9, 0], [9, 4], [14, 4], [14, 16], [0, 16]]);
    let hole = polygon([[3, 6], [3, 11], [7, 11], [7, 6]]);
    publish(core::array::from_fn::<_, 10, _>(|i| {
        if i < 6 { outline[i] } else { hole[i - 6] }
    }), &[6, 10])
}

fn transverse_bands(first: [i32; 2]) -> PublishedRegion {
    let rows = [rect(-2, first[0], 21, first[1]), rect(-2, 7, 21, 10), rect(-2, 12, 21, 15)];
    publish(core::array::from_fn::<_, 12, _>(|i| rows[i / 4][i % 4]), &[4, 8, 12])
}

fn ledger([a, b]: [&PublishedRegion; 2], capacity: u64) -> ResourceLedger {
    let control = control_bytes(LineArc).unwrap().max(window::control_bytes().unwrap())
        .max(cross_profile::control_bytes().unwrap()).max(orthogonal_strips::control_bytes().unwrap());
    ResourceLedger::new(borrowed_bytes(a, b).unwrap(), control, capacity, capacity).unwrap()
}

#[test]
fn orthogonal_strips_mine_stepped_plate_with_hole() {
    let a = stepped_plate();
    let b = transverse_bands([1, 3]);
    let inputs = [&a, &b];
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    let result = orthogonal_strips::prepare(inputs, &budget, TOKEN, |_| {})
        .unwrap().expect("带间转折及孔端可略过").finish(TOKEN).unwrap();
    expect_walks(&result, &[
        &[[0, 1], [9, 1], [9, 3], [0, 3]].map(integral),
        &[[0, 7], [3, 7], [3, 10], [0, 10]].map(integral),
        &[[7, 7], [14, 7], [14, 10], [7, 10]].map(integral),
        &[[0, 12], [14, 12], [14, 15], [0, 15]].map(integral),
    ]);
    let swapped = boolean_published_regions(&b, &a, Intersection, TOKEN).unwrap();
    let generic = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
    super::window::assert_same(&generic, &result);
    super::window::assert_same(&swapped, &result);
    drop(a);
    drop(b);
    let replay = boolean_published_regions(&result, &result, Intersection, TOKEN).unwrap();
    super::window::assert_same(&replay, &result);
}

#[test]
fn orthogonal_strips_reverts_for_internal_turn_and_regularizes_contact() {
    let a = stepped_plate();
    let b = transverse_bands([2, 6]);
    let inputs = [&a, &b];
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    assert!(orthogonal_strips::prepare(inputs, &budget, TOKEN, |_| {}).unwrap().is_none());
    assert_eq!(budget.snapshot().used, budget.snapshot().exit);
    let result = boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap();
    let generic = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
    super::window::assert_same(&generic, &result);

    let cover = release(rect(-2, -2, 18, 18));
    let inputs = [&a, &cover];
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    assert!(orthogonal_strips::prepare(inputs, &budget, TOKEN, |_| {}).unwrap().is_none());
    let with_hole = boolean_published_regions(&a, &cover, Intersection, TOKEN).unwrap();
    super::window::assert_same(&a, &with_hole);
    assert!((0..with_hole.component_count()).any(|id|
        with_hole.component(id).unwrap().kind == cosmos_region_boundary::RegionComponentKind::Hole));

    let a = release(rect(0, 0, 3, 3));
    for b in [release(rect(3, 0, 5, 3)), release(rect(3, 3, 5, 5))] {
        let inputs = [&a, &b];
        let budget = ledger(inputs, WORKING_SET_LIMIT);
        let result = orthogonal_strips::prepare(inputs, &budget, TOKEN, |_| {})
            .unwrap().expect("交域只含零面积").finish(TOKEN).unwrap();
        assert_eq!((result.edge_count(), result.walk_count(), result.component_count()), (0, 0, 1));
    }
}

#[test]
fn orthogonal_strips_budget_and_cancellation_are_atomic() {
    let a = stepped_plate();
    let b = transverse_bands([1, 3]);
    let inputs = [&a, &b];
    let measured = ledger(inputs, WORKING_SET_LIMIT);
    let prepared = orthogonal_strips::prepare(inputs, &measured, TOKEN, |_| {}).unwrap().unwrap();
    let peak = measured.snapshot().high_water;
    drop(prepared.finish(TOKEN).unwrap());
    assert_eq!(measured.snapshot().state, LedgerState::ClosedWithResult);

    let tight = ledger(inputs, peak - 1);
    let result = super::super::run_selected(inputs, Intersection, LineArc, &tight, TOKEN, true, || panic!("预算不足时到达提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().state, tight.snapshot().used, tight.snapshot().pending), (LedgerState::Sealed, tight.snapshot().exit, 0));

    let cancel = CancellationState::new();
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    let result = super::super::run_selected(inputs, Intersection, LineArc, &budget, cancel.token(), true, || cancel.request_cancel());
    assert_eq!(result.err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!((budget.snapshot().state, budget.snapshot().used, budget.snapshot().pending), (LedgerState::Sealed, budget.snapshot().exit, 0));
}

#[test]
fn orthogonal_strips_fractional_edges_match_integer_canonical_order() {
    use crate::event_merge_support::{line_points, r};
    let a = release(rect(0, 0, 4, 1));
    let points = [[r(1, 1), r(1, 2)], [r(5, 1), r(1, 2)], [r(5, 1), r(2, 3)], [r(1, 1), r(2, 3)]];
    let lines = [[(0, 1), (1, 1), (-1, 2)], [(1, 1), (0, 1), (-5, 1)],
        [(0, 1), (1, 1), (-2, 3)], [(1, 1), (0, 1), (-1, 1)]];
    let b = publish(core::array::from_fn::<_, 4, _>(|i| line_points(lines[i], points[i], points[(i + 1) % 4])), &[4]);
    let inputs = [&a, &b];
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    let exact = orthogonal_strips::prepare(inputs, &budget, TOKEN, |_| {})
        .unwrap().expect("有理轴向材料应命中").finish(TOKEN).unwrap();
    let generic = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
    super::window::assert_same(&generic, &exact);
    // (0,2,-1) 先于 (0,3,-2)，数值偏移 -1/2 与 -2/3 的次序与此相反。
    assert_eq!(super::point(&exact, exact.edge(0).unwrap().endpoints[0])[1], (1, 2));
}

fn round_comb<const N: usize>(
    fingers: &[[i32; 2]], side: i32, shift: [i32; 2], scale: i32, turn: bool,
) -> PublishedRegion {
    use crate::event_merge_support::{arc, line};
    use cosmos_intersection::ArcDirection::Counterclockwise;

    let place = |[x, y]: [i32; 2]| {
        let [x, y] = if turn { [side - y, x] } else { [x, y] };
        [shift[0] + scale * x, shift[1] + scale * y]
    };
    let straight = |a, b| {
        let [p @ [x, y], q @ [u, v]] = [place(a), place(b)];
        let carrier = if x == u { [1, 0, -x] } else { assert_eq!(y, v); [0, 1, -y] };
        line(carrier, p, q)
    };
    let mut specs = vec![straight([0, -8], [side, -8]), straight([side, -8], [side, -6])];
    let mut previous = side;
    for &[x, r] in fingers.iter().rev() {
        let y = side + r;
        let [h, k] = place([x, y]);
        specs.push(straight([previous, -6], [x + r, -6]));
        specs.push(straight([x + r, -6], [x + r, y]));
        specs.push(arc([h, k, (scale * r).pow(2)], place([x + r, y]), place([x - r, y]), Counterclockwise));
        specs.push(straight([x - r, y], [x - r, -6]));
        previous = x - r;
    }
    specs.push(straight([previous, -6], [0, -6]));
    specs.push(straight([0, -6], [0, -8]));
    let specs: [Spec; N] = specs.try_into().ok().unwrap();
    publish(specs, &[N])
}

#[test]
fn orthogonal_strips_round_caps_match_at_bounds_and_scale() {
    let a_fingers = [[7, 2], [21, 5], [40, 3], [61, 7], [85, 4]];
    let b_fingers = [[10, 4], [24, 2], [37, 5], [58, 6], [83, 3]];
    for (shift, scale) in [([0, 0], 1), ([100_000_000, -120_000_000], 4001)] {
        let a = round_comb::<24>(&a_fingers, 97, shift, scale, false);
        let b = round_comb::<24>(&b_fingers, 97, shift, scale, true);
        let inputs = [&a, &b];
        let budget = ledger(inputs, WORKING_SET_LIMIT);
        let result = super::super::run_selected(inputs, Intersection, LineArc, &budget, TOKEN, true, || {}).unwrap();
        let mut expected = Vec::new();
        for [x, r] in a_fingers {
            for [y, s] in b_fingers {
                expected.push([[x - r, y - s], [x + r, y - s], [x + r, y + s], [x - r, y + s]]
                    .map(|[x, y]| integral([shift[0] + scale * x, shift[1] + scale * y])));
            }
        }
        let expected = expected.iter().map(|path| path.as_slice()).collect::<Vec<_>>();
        expect_walks(&result, &expected);
        let other_budget = ledger(inputs, WORKING_SET_LIMIT);
        let other = orthogonal_strips::prepare(inputs, &other_budget, TOKEN, |_| {})
            .unwrap().expect("全圆外盒在共同框边缘").finish(TOKEN).unwrap();
        super::window::assert_same(&result, &other);
        if scale == 1 {
            let generic = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
            super::window::assert_same(&result, &generic);
        }
    }
}

#[test]
fn orthogonal_strips_grid16_whole_call_working_set() {
    let fingers = core::array::from_fn::<_, 16, _>(|i| [12 * (i as i32) + 6, 2]);
    let a = round_comb::<68>(&fingers, 192, [0, 0], 1, false);
    let b = round_comb::<68>(&fingers, 192, [0, 0], 1, true);
    let inputs = [&a, &b];
    let budget = ledger(inputs, WORKING_SET_LIMIT);
    let result = super::super::run_selected(inputs, Intersection, LineArc, &budget, TOKEN, true, || {}).unwrap();
    assert_eq!((result.edge_count(), result.walk_count()), (1024, 256));
    assert_eq!(budget.snapshot().state, LedgerState::ClosedWithResult);
    println!("grid16 受控调用峰值 {} 字节，输入借用 {}，固定退出控制 {}",
        budget.snapshot().high_water, budget.snapshot().borrowed, budget.snapshot().exit);
}
