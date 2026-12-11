use super::{CheckedEventEmbedding, Payload, prepare};
use crate::{
    check_complete_event_embedding, with_complete_contour_events,
    event_merge_support::{Spec, arc, fragments, line, line_points, overlap::segment::q, r},
};
use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::Open, ContourInput};
use cosmos_numeric::QuadraticBranch;
use cosmos_runtime::ResourceLedger;

const TOKEN: CancellationToken<'_> = CancellationToken::empty();

fn with_checked<const N: usize>(specs: [Spec; N], visit: impl FnOnce(&CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, &ResourceLedger)) {
    let ledger = ResourceLedger::new(0, 0, u64::MAX, u64::MAX).unwrap();
    fragments(specs, |fragments| {
        let contours = core::array::from_fn::<_, N, _>(|i| ContourInput { fragments: core::slice::from_ref(&fragments[i]), closure: Open });
        with_complete_contour_events(&contours, N, [8, 8], &ledger, TOKEN, |complete| {
            let checked = check_complete_event_embedding(complete, &contours, &ledger, TOKEN)?;
            visit(&checked, &ledger);
            Ok(())
        }).unwrap();
    });
    ledger.seal().unwrap();
}

#[test]
fn disjoint_lines_reject_valid_size_foreign_sources_and_wrong_payload_records() {
    with_checked([
        line([1, 0, -3], [3, 0], [3, 8]), line([0, 1, -1], [8, 1], [15, 1]),
        line([1, 0, -3], [3, 4], [3, 11]), line([0, 1, -1], [10, 1], [18, 1]),
    ], |checked, ledger| {
        let (words, shape) = prepare(checked, 2, 8, ledger, TOKEN, |_| Ok(())).unwrap().unwrap().into_parts();
        assert_eq!((shape.points, shape.edges, shape.sources), (4, 2, 2));
        let data = Payload { words: words.as_slice(), shape };
        assert_eq!(data.edge(0).unwrap().endpoints, [0, 1]);
        assert_eq!(data.edge(1).unwrap().endpoints, [2, 3]);
        drop(words);

        let before = ledger.snapshot().used;
        for mutation in 0..5 {
            let error = prepare(checked, 2, 8, ledger, TOKEN, |words| {
                let point = words[4] as usize;
                let edge = words[8] as usize;
                let second_edge = words[9] as usize;
                let last_claim = words.len() - 2;
                match mutation {
                    // 来源目录的声明、正则点序、载体类型、双侧来源映射及精确位置各自受检。
                    0 => words[1] = 1,
                    1 => words[edge] = 2,
                    2 => words[edge + 4] = 1,
                    3 => words.swap(second_edge - 2, last_claim),
                    4 => words[point + 4] += 1,
                    _ => unreachable!(),
                }
                Ok(())
            }).err().unwrap();
            assert_eq!(error.code, ErrorCode::CandidateRejected, "变异 {mutation}");
            assert_eq!(ledger.snapshot().used, before);
        }
    });
}

#[test]
fn disjoint_lines_keeps_exact_quadratic_endpoint_but_rejects_shared_vertices_for_fast_path() {
    let support = [(0, 1), (1, 1), (0, 1)];
    let pt = |x| [x, r(0, 1)];
    with_checked([
        line_points(support, pt(r(0, 1)), pt(q((0, 1), true, (3, 1)))),
        line([0, 1, 0], [0, 0], [2, 0]),
    ], |checked, ledger| {
        let (words, shape) = prepare(checked, 1, 8, ledger, TOKEN, |_| Ok(())).unwrap().unwrap().into_parts();
        let data = Payload { words: words.as_slice(), shape };
        assert_eq!(shape.edges, 1);
        let (branch, root) = data.point(1).unwrap().0[0].radical().unwrap();
        assert!(matches!(branch, QuadraticBranch::Positive));
        assert_eq!((root.numerator_limbs(), root.denominator_limbs()), (&[3][..], &[1][..]));
    });
    with_checked([
        line([0, 1, 0], [0, 0], [8, 0]), line([0, 1, 0], [1, 0], [7, 0]),
        line([1, 0, -3], [3, -2], [3, 2]),
    ], |checked, ledger| {
        assert!(prepare(checked, 1, 8, ledger, TOKEN, |_| panic!("关联子图须走通用规范化")).unwrap().is_none());
    });
}

#[test]
fn disjoint_arcs_preserve_orientation_order_and_radius() {
    with_checked([
        line([0, 1, -20], [0, 20], [4, 20]),
        arc([0, 0, 25], [5, 0], [0, -5], Counterclockwise),
        arc([0, 0, 100], [-10, 0], [0, 10], Counterclockwise),
        line([0, 1, -20], [2, 20], [6, 20]),
        arc([0, 0, 25], [-5, 0], [0, 5], Counterclockwise),
        arc([0, 0, 100], [0, 10], [-10, 0], Clockwise),
    ], |checked, ledger| {
        let (words, shape) = prepare(checked, 3, 8, ledger, TOKEN, |_| Ok(())).unwrap().unwrap().into_parts();
        assert_eq!((shape.points, shape.edges, shape.sources), (8, 4, 4));
        let data = Payload { words: words.as_slice(), shape };
        assert!(matches!(data.edge(0).unwrap().carrier, crate::SupportCarrier::Line { .. }));
        for (index, radius, endpoints) in [(1, 25, [1, 2]), (2, 25, [7, 3]), (3, 100, [0, 4])] {
            let edge = data.edge(index).unwrap();
            let crate::SupportCarrier::Circle { radius_squared, .. } = edge.carrier else { panic!("应保留圆弧"); };
            assert_eq!(radius_squared.numerator_limbs(), [radius]);
            assert_eq!(edge.endpoints, endpoints);
        }
        drop(words);
        let before = ledger.snapshot().used;
        for mutation in 0..2 {
            let rejected = prepare(checked, 3, 8, ledger, TOKEN, |words| {
                // 第一弧的头两个字是有向端号，随后第二表给出其子区间位置。
                let arc = words[8 + 8 + 1] as usize;
                let piece = words[8 + 8 + 4 + 1] as usize;
                if mutation == 0 { words.swap(arc, arc + 1); }
                else { words[piece - 2] += 1; }
                Ok(())
            }).err().unwrap();
            assert_eq!(rejected.code, ErrorCode::CandidateRejected);
            assert_eq!(ledger.snapshot().used, before);
        }
    });
}
