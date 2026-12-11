use super::*;
use crate::event_merge_support::{line_points, r};
use cosmos_intersection::{
    FragmentIntersectionComponent, fragment_pair_capacity, fragment_pair_intersection,
};

#[test]
fn frozen_noncanonical_limbs_sign_and_radical_are_rejected() {
    fragments([
        arc([2, -3, 2], [3, -2], [1, -2], Counterclockwise),
        arc([2, -3, 2], [1, -2], [3, -2], Counterclockwise),
    ], |input| with_candidate(&each_open(&input), |candidate, batch| {
        let plan = Plan::new(candidate, batch, TOKEN).unwrap();
        let peak = plan.peak().unwrap();
        for (case, name) in ["分子高字为零", "分母高字为零", "符号和幅值矛盾", "负根内数", "平方根内数", "零根内数"].into_iter().enumerate() {
            let ledger = ResourceLedger::new(0, 0, peak, peak).unwrap();
            let result = publish(candidate, batch, &ledger, TOKEN, |words| {
                // 左锚点的 x 为 2−√2。原根内数 2/1 每个幅值恰一字。
                let directory = 2 * plan.shape.contours;
                let center = words[directory] as usize + 1;
                let radical = center + 3 + words[center + 1] as usize + words[center + 2] as usize;
                assert_eq!(&words[radical..radical + 5], &[1, 1, 1, 2, 1]);
                match case {
                    0 => words[radical + 3] = 0,
                    1 => words[radical + 4] = 0,
                    2 => words[radical] = 0,
                    3 => words[radical] = 2,
                    4 => words[radical + 3] = 4,
                    5 => {
                        let next_record = words[directory + 1] as usize;
                        words[radical] = 0;
                        words[radical + 1] = 0;
                        words.copy_within(radical + 4..next_record, radical + 3);
                    }
                    _ => unreachable!(),
                }
                Ok(())
            });
            assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected, "{name}");
            let state = ledger.snapshot();
            assert_eq!(state.state, LedgerState::Sealed, "{name}");
            assert_eq!((state.used, state.pending), (0, 0), "{name}");
        }
    }));
}

#[test]
fn published_intersection_retains_multi_limb_denominator_and_sources() {
    let released = fragments([
        line_points([(65521, 1), (65520, 1), (-1, 1)], [r(0, 1), r(1, 65520)], [r(1, 65521), r(0, 1)]),
        line_points([(-65519, 1), (65521, 1), (-1, 1)], [r(0, 1), r(1, 65521)], [r(1, 1), r(65520, 65521)]),
    ], |input| release_after_publish(&each_open(&input)));
    assert_eq!((released.point_count(), released.edge_count(), released.source_count()), (5, 4, 2));
    let point = released.point(2).unwrap();
    assert_crossing(point);
    for (edge_index, (end_indices, source)) in [([0, 2], 1), ([1, 2], 0), ([2, 3], 0), ([2, 4], 1)].into_iter().enumerate() {
        let edge = released.edge(edge_index).unwrap();
        assert_eq!(edge.endpoints, end_indices);
        assert_eq!(edge.subinterval_count(), 1);
        let piece = released.subinterval(edge_index, 0).unwrap();
        assert_crossing(piece.endpoints[usize::from(end_indices[1] == 2)]);
        assert_eq!(piece.sources().collect::<Vec<_>>(), [(source, SourceDirection::Forward)]);
        let origin = released.source(source).unwrap();
        assert_eq!((origin.contour, origin.fragment), (source, 0));
    }
    let edge = released.edge_input(0, TOKEN).unwrap();
    let mut scratch = vec![0; edge.reborrow_workspace_layout(TOKEN).unwrap().capacity()];
    let edge = edge.reborrow(&mut scratch, TOKEN).unwrap();
    // 两个许可不同，求交容量按实际载体与端点分别规划。
    let (h, e) = edge.component_bits();
    assert_eq!((h, e), (16, 33));
    let view = edge.view(&mut scratch, TOKEN).unwrap();
    let segment = view.fragment();
    let cap = fragment_pair_capacity(segment, segment, h, e).unwrap();
    scratch.resize(cap.workspace_layout().capacity(), 0);
    let mut output = vec![0; cap.output_layout().capacity()];
    let overlap = fragment_pair_intersection(segment, segment, &mut scratch, &mut output, &cap, TOKEN).unwrap();
    assert_eq!(overlap.len(), 1);
    let Some(FragmentIntersectionComponent::Segment(segment)) = overlap.get(0) else { panic!("应为同线重叠") };
    let [_, crossing] = segment.endpoints();
    assert_crossing(crate::SupportPoint::from_input(crossing));
}

fn assert_crossing(point: crate::SupportPoint<'_>) {
    // Cramer 分母 65521² + 65520·65519。两个分子与其互素。
    let [x, y] = point.0;
    for (part, numerator) in [(x, 1), (y, 131040)] {
        assert!(part.radical().is_none());
        let value = part.center();
        assert!(matches!(value.sign(), IntegerSign::Positive));
        assert_eq!(value.numerator_limbs(), [numerator]);
        assert_eq!(value.denominator_limbs(), [4_290_839_025, 1]);
    }
}
