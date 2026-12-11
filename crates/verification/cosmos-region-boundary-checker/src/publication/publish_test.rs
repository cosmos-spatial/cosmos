use super::*;
use crate::{
    PublishedRegionGeometry::{Arc, Segment}, RegionRational,
    arrangement_components_fixture::TOKEN,
    event_merge_support::{Spec, arc, each_open, fragments, line, r, overlap::{segment::{common::Input, q}, with_points}},
    fixture::{certify_numbering, circle, with_numbering},
    region_boundary_fixture::{with_checked, with_shapes},
};
use cosmos_foundation::CancellationState;
use cosmos_intersection::{
    ArcDirection::{Clockwise as CW, Counterclockwise as CCW}, FragmentIntersectionComponent,
    FragmentIntersectionPoint, PrimitiveFragment, RationalLineInput, fragment_pair_capacity,
    fragment_pair_intersection,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use core::mem::discriminant;

const BORROWED: u64 = 17;
const EXIT: u64 = 19;

fn ledger(dynamic: u64) -> ResourceLedger {
    let reserved = BORROWED + EXIT + dynamic;
    ResourceLedger::new(BORROWED, EXIT, reserved, reserved).unwrap()
}

fn with_certificate<const N: usize>(shapes: [Spec; N], test: impl FnOnce(&CheckedRegionBoundaryNumbering<'_, '_, '_>)) {
    with_shapes(shapes, [0; N], 0, |source| with_numbering(source, |candidate| {
        test(&certify_numbering(source, candidate));
    }));
}

fn finalize(checked: &CheckedRegionBoundaryNumbering<'_, '_, '_>) -> PublishedRegion {
    let peak = region_publication_allocation_bytes(checked, TOKEN).unwrap();
    let ledger = ledger(peak);
    let result = publish_region(checked, &ledger, TOKEN).unwrap();
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::ClosedWithResult);
    assert_eq!((snapshot.used, snapshot.pending, snapshot.high_water), (EXIT + peak, 0, BORROWED + EXIT + peak));
    result
}

fn release<const N: usize>(shapes: [Spec; N]) -> PublishedRegion {
    let mut result = None;
    with_certificate(shapes, |checked| result = Some(finalize(checked)));
    result.unwrap()
}

fn irrational_circle() -> [Spec; 2] {
    [arc([2, -3, 2], [3, -2], [1, -2], CCW), arc([2, -3, 2], [1, -2], [3, -2], CCW)]
}

fn expect_integer(value: RegionRational<'_>, expected: i32) {
    let sign = match expected.cmp(&0) {
        core::cmp::Ordering::Less => IntegerSign::Negative,
        core::cmp::Ordering::Equal => IntegerSign::Zero,
        core::cmp::Ordering::Greater => IntegerSign::Positive,
    };
    assert_eq!(discriminant(&value.sign()), discriminant(&sign));
    assert_eq!(value.denominator_limbs(), [1]);
    let magnitude = expected.unsigned_abs();
    let limbs = if magnitude == 0 { &[] } else { core::slice::from_ref(&magnitude) };
    assert_eq!(value.numerator_limbs(), limbs);
}

#[test]
fn published_circle_reads_irrational_anchors_after_sources_and_ledger_end() {
    let region = release(irrational_circle());
    assert_eq!((region.point_count(), region.edge_count(), region.walk_count(), region.component_count()), (2, 2, 1, 2));
    for (index, branch) in [QuadraticBranch::Negative, QuadraticBranch::Positive].into_iter().enumerate() {
        let [x, y] = region.point(index).unwrap().0;
        expect_integer(x.center(), 2);
        expect_integer(y.center(), -3);
        assert!(y.radical().is_none());
        let (sign, radicand) = x.radical().unwrap();
        assert_eq!(discriminant(&sign), discriminant(&branch));
        expect_integer(radicand, 2);
        let edge = region.edge(index).unwrap();
        assert_eq!(edge.endpoints, [index, 1 - index]);
        assert_eq!((edge.successor, edge.walk, edge.left_component, edge.right_component), (1 - index, 0, 1, 0));
        let Arc { h, k, radius_squared, direction } = edge.geometry else { panic!("应为解析圆弧") };
        assert!(matches!(direction, CCW));
        expect_integer(h, 2);
        expect_integer(k, -3);
        expect_integer(radius_squared, 2);
    }
}

#[test]
fn published_input_arc_ends_preserve_and_verify_both_radical_branches() {
    let region = fragments(irrational_circle(), |source_arcs| {
        let PrimitiveFragment::Arc { circle, .. } = source_arcs[0] else { panic!("应为解析圆弧") };
        let left = q((2, 1), false, (2, 1));
        let right = q((2, 1), true, (2, 1));
        let y = r(-3, 1);
        with_points([left, y, right, y, left, y, right, y], |[left, right, ..]| {
            let arcs = [
                PrimitiveFragment::Arc { circle, endpoints: [left, right], direction: CCW },
                PrimitiveFragment::Arc { circle, endpoints: [right, left], direction: CCW },
            ];
            let mut result = None;
            with_checked(&each_open(&arcs), &[0; 2], 0, |source| with_numbering(source, |candidate| {
                assert_eq!(candidate.point_count(), 2);
                for index in 0..2 {
                    let Some(FragmentIntersectionPoint::Input(point)) = candidate.point(index) else {
                        panic!("规范点应来自原始无理弧端")
                    };
                    assert!(point.x.radicand().is_some());
                    assert!(matches!((index, point.x.sign()), (0, IntegerSign::Negative) | (1, IntegerSign::Positive)));
                }

                let checked = certify_numbering(source, candidate);
                result = Some(finalize(&checked));
                let plan = Plan::new(&checked, TOKEN).unwrap();
                let ledger = ledger(plan.allocation_bytes);
                let invalid = publish(&checked, &ledger, TOKEN, |words| {
                    let branch = words[0] as usize;
                    assert_eq!(words[branch], 1);
                    words[branch] = 2;
                }, || panic!("错值未拒绝 原始无理弧端分支"));
                assert_eq!(invalid.err().unwrap().code, ErrorCode::CandidateRejected);
                assert_sealed(&ledger, plan.payload.allocation_bytes());
            }));
            result.unwrap()
        })
    });
    for (index, branch) in [QuadraticBranch::Negative, QuadraticBranch::Positive].into_iter().enumerate() {
        let [x, y] = region.point(index).unwrap().0;
        expect_integer(x.center(), 2);
        expect_integer(y.center(), -3);
        assert!(y.radical().is_none());
        let (actual, radicand) = x.radical().unwrap();
        assert_eq!(discriminant(&actual), discriminant(&branch));
        expect_integer(radicand, 2);
    }
}

#[test]
fn published_tangent_hole_retains_cyclic_walk_and_per_edge_right_component() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    let region = release([d, a, c, b]);
    assert_eq!((region.point_count(), region.edge_count(), region.walk_count(), region.component_count()), (3, 4, 1, 3));
    let walk = region.walk(0).unwrap();
    assert_eq!((walk.left_component, walk.edge_count(), walk.edge(0)), (1, 4, Some(0)));
    let mut seen = [false; 4];
    for (position, i) in walk.edges().enumerate() {
        assert!(!seen[i]);
        seen[i] = true;
        let edge = region.edge(i).unwrap();
        let next = walk.edge((position + 1) % 4).unwrap();
        assert_eq!((edge.walk, edge.successor, edge.left_component), (0, next, 1));
        assert_eq!(edge.endpoints[1], region.edge(next).unwrap().endpoints[0]);
        assert_eq!(edge.right_component, if i < 2 { 2 } else { 0 });
        let Arc { direction, .. } = edge.geometry else { panic!("应为解析圆弧") };
        assert_eq!(discriminant(&direction), discriminant(&if i < 2 { CW } else { CCW }));
    }
    for (index, (kind, members)) in [(Exterior, &[2, 3][..]), (Interior, &[0]), (Hole, &[0, 1])].into_iter().enumerate() {
        let component = region.component(index).unwrap();
        assert_eq!(component.kind, kind);
        assert_eq!(component.members().collect::<Vec<_>>(), members);
        assert_eq!(component.member(members.len()), None);
    }
    assert_eq!(walk.edge(4), None);
    assert!(region.point(3).is_none() && region.edge(4).is_none());
    assert!(region.walk(1).is_none() && region.component(3).is_none());
}

#[test]
fn published_segment_keeps_all_limbs_of_a_rational_carrier() {
    let region = fragments([
        line([0, 1, 0], [0, 0], [3, 0]),
        line([5, 3, -15], [3, 0], [0, 5]),
        line([1, 0, 0], [0, 5], [0, 0]),
    ], |input| {
        let mut large = Input::new(&[3, 1], IntegerSign::Positive, &[1, 1]);
        let scale = large.view();
        let PrimitiveFragment::Segment { line, endpoints } = input[0] else { panic!("应为线段") };
        let input = [PrimitiveFragment::Segment { line: RationalLineInput { b: &scale, ..line }, endpoints }, input[1], input[2]];
        let mut result = None;
        with_checked(&each_open(&input), &[0; 3], 0, |source| with_numbering(source, |candidate| {
            result = Some(finalize(&certify_numbering(source, candidate)));
        }));
        result.unwrap()
    });
    assert_eq!((region.point_count(), region.edge_count(), region.walk_count()), (3, 3, 1));
    let horizontal = (0..region.edge_count()).filter_map(|i| match region.edge(i)?.geometry {
        Segment { a, b, c } if matches!((a.sign(), c.sign()), (IntegerSign::Zero, IntegerSign::Zero)) => Some((i, b)),
        _ => None,
    }).collect::<Vec<_>>();
    let &[(id, b)] = horizontal.as_slice() else { panic!("应为唯一一条水平区域边") };
    assert!(matches!(b.sign(), IntegerSign::Positive));
    assert_eq!(b.numerator_limbs(), [3, 1]);
    assert_eq!(b.denominator_limbs(), [1, 1]);

    let edge = region.edge_input(id, TOKEN).unwrap();
    let mut scratch = vec![0; edge.reborrow_workspace_layout(TOKEN).unwrap().capacity()];
    let edge = edge.reborrow(&mut scratch, TOKEN).unwrap();
    let (h, e) = edge.component_bits();
    assert_eq!((h, e), (33, 2));
    let view = edge.view(&mut scratch, TOKEN).unwrap();
    let fragment = view.fragment();
    let PrimitiveFragment::Segment { line, .. } = fragment else { panic!("应为线段输入") };
    assert!(matches!(line.b.numerator().sign(), IntegerSign::Positive));
    assert_eq!(line.b.numerator().magnitude().limbs(), [3, 1]);
    assert_eq!(line.b.denominator().limbs(), [1, 1]);
    let cap = fragment_pair_capacity(fragment, fragment, h, e).unwrap();
    scratch.resize(cap.workspace_layout().capacity(), 0);
    let mut output = vec![0; cap.output_layout().capacity()];
    let hit = fragment_pair_intersection(fragment, fragment, &mut scratch, &mut output, &cap, TOKEN).unwrap();
    assert_eq!(hit.len(), 1);
    let Some(FragmentIntersectionComponent::Segment(segment)) = hit.get(0) else { panic!("应为同线重叠") };
    for (point, x) in segment.endpoints().into_iter().zip([&[][..], &[3][..]]) {
        assert!(point.x.radicand().is_none() && point.y.radicand().is_none());
        assert_eq!(point.x.center().numerator().magnitude().limbs(), x);
        assert_eq!(point.x.center().denominator().limbs(), [1]);
        assert!(matches!(point.y.center().numerator().sign(), IntegerSign::Zero));
    }
}

#[test]
fn empty_region_has_one_exterior_and_no_boundary_members() {
    let region = release([]);
    assert_eq!((region.point_count(), region.edge_count(), region.walk_count(), region.component_count()), (0, 0, 0, 1));
    let exterior = region.component(0).unwrap();
    assert_eq!(exterior.kind, Exterior);
    assert_eq!((exterior.member_count(), exterior.members().next()), (0, None));
    assert!(region.point(0).is_none() && region.edge(0).is_none() && region.walk(0).is_none());
    assert!(region.component(usize::MAX).is_none());
}

fn assert_sealed(ledger: &ResourceLedger, high_water_dynamic: u64) {
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!((snapshot.used, snapshot.pending, snapshot.high_water), (EXIT, 0, BORROWED + EXIT + high_water_dynamic));
}

#[test]
fn real_frozen_records_reject_changed_numeric_and_topology_fields() {
    with_certificate(irrational_circle(), |checked| {
        let plan = Plan::new(checked, TOKEN).unwrap();
        for (record, field, original, changed, name) in [
            (0, 0, 1, 2, "无理锚点分支"),
            (0, 9, 2, 3, "锚点根内数"),
            (2, 5, 0, 1, "逐边右侧分量"),
            (2, 6, 2, 1, "圆弧方向"),
            (4, 2, 0, 1, "规范游走成员"),
            (5, 2, 0, 1, "外部分量成员"),
        ] {
            let ledger = ledger(plan.allocation_bytes);
            let result = publish(checked, &ledger, TOKEN, |words| {
                let slot = words[record] as usize + field;
                assert_eq!(words[slot], original, "{name}");
                words[slot] = changed;
            }, || panic!("错值未拒绝 {name}"));
            assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected, "{name}");
            assert_sealed(&ledger, plan.payload.allocation_bytes());
        }
    });
}

#[test]
fn budget_and_cancellation_use_the_actual_commit_boundary() {
    with_certificate(irrational_circle(), |checked| {
        let peak = region_publication_allocation_bytes(checked, TOKEN).unwrap();
        let short = ledger(peak - 1);
        assert_eq!(publish_region(checked, &short, TOKEN).err().unwrap().code, ErrorCode::BudgetExceeded);
        assert_sealed(&short, 0);

        let state = CancellationState::new();
        state.request_cancel();
        let early = ledger(peak - 1);
        assert_eq!(publish_region(checked, &early, state.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert_sealed(&early, 0);

        let state = CancellationState::new();
        let late = ledger(peak);
        let result = publish(checked, &late, state.token(), |_| {}, || {
            let before = late.snapshot();
            assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, EXIT + peak, 0));
            state.request_cancel();
        });
        assert_eq!(result.err().unwrap().code, ErrorCode::Cancelled);
        assert_sealed(&late, peak);
    });
}
