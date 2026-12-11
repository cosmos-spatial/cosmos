use super::*;
use std::vec::Vec;

#[derive(Clone, Copy)]
struct Edge {
    endpoints: [usize; 2],
    coefficients: [i32; 3],
    circle: bool,
    source: usize,
}

#[test]
fn frozen_equal_coverage_does_not_hide_an_uncut_intersection() {
    fragments([
        line([0, 1, 0], [-2, 0], [2, 0]),
        line([1, 0, 0], [0, -2], [0, 2]),
    ], |input| {
        let points = [[-2, 0], [0, -2], [0, 2], [2, 0]];
        let edges = [
            Edge { endpoints: [0, 3], coefficients: [0, 1, 0], circle: false, source: 0 },
            Edge { endpoints: [1, 2], coefficients: [1, 0, 0], circle: false, source: 1 },
        ];
        assert_rejected(&each_open(&input), &points, &edges);
    });
}

#[test]
fn frozen_branch_point_does_not_hide_a_through_edge() {
    fragments([
        line([0, 1, 0], [-2, 0], [2, 0]),
        line([1, 0, 0], [0, 0], [0, 2]),
    ], |input| {
        let points = [[-2, 0], [0, 0], [0, 2], [2, 0]];
        let edges = [
            Edge { endpoints: [0, 3], coefficients: [0, 1, 0], circle: false, source: 0 },
            Edge { endpoints: [1, 2], coefficients: [1, 0, 0], circle: false, source: 1 },
        ];
        assert_rejected(&each_open(&input), &points, &edges);
    });
}

#[test]
fn frozen_middle_wrapping_arc_cannot_duplicate_open_support() {
    fragments([
        arc([0, 0, 25], [-5, 0], [0, -5], Counterclockwise),
        arc([0, 0, 25], [0, 5], [3, 4], Counterclockwise),
        arc([0, 0, 25], [5, 0], [4, 3], Counterclockwise),
    ], |input| {
        let points = [[-5, 0], [0, -5], [0, 5], [3, 4], [4, 3], [5, 0]];
        let edges = [[0, 1], [2, 3], [5, 4]].map(|endpoints| Edge {
            endpoints, coefficients: [0, 0, 25], circle: true, source: 0,
        });
        let edges = core::array::from_fn::<_, 3, _>(|i| Edge { source: i, ..edges[i] });
        assert_rejected(&each_open(&input), &points, &edges);
    });
}

fn assert_rejected(contours: &[ContourInput<'_, '_, '_>], points: &[[i32; 2]], edges: &[Edge]) {
    let shape = Shape {
        contours: contours.len(), sources: contours.len(),
        points: points.len(), edges: edges.len(),
        pieces: edges.len(), claims: edges.len(),
        directory: 2 * contours.len() + points.len() + 2 * edges.len(),
    };
    let words = synthetic_payload(shape, points, edges);
    with_candidate(contours, |valid, batch| {
        let (h, e) = batch.component_limits();
        let plan = Plan::from_payload(shape, words.len(), valid.component_limit(), [h, e]).unwrap();
        let peak = plan.peak().unwrap();
        let ledger = ResourceLedger::new(0, 0, peak, peak).unwrap();
        let mut owner = BudgetedBuffer::try_allocate(&ledger, plan.payload).unwrap();
        for &word in &words {
            owner.loan().append(word).unwrap();
        }
        let owner = owner.freeze(words.len()).ok().unwrap();
        let data = Payload { shape, words: owner.as_slice() };
        assert_eq!(verify(data, batch.original_contours(), [h, e], &plan, &ledger, TOKEN).unwrap_err().code, ErrorCode::CandidateRejected);
        assert_eq!(ledger.snapshot().used, owner.allocation_bytes());
        drop(owner);
        assert_eq!(ledger.snapshot().used, 0);
    });
}

// 邻接和覆盖均由实际原始片段给出。每条测试边只含一条同支撑子区间，
// 可据此构造拓扑错误但双向覆盖保持的冻结候选。
fn synthetic_payload(shape: Shape, points: &[[i32; 2]], edges: &[Edge]) -> Vec<u32> {
    let header = 2 * shape.contours;
    let mut words = vec![0; shape.directory];
    for i in 0..shape.contours {
        words[2 * i] = i as u32;
    }
    for (i, &point) in points.iter().enumerate() {
        words[header + i] = words.len() as u32;
        put_point(&mut words, point);
    }
    for (i, edge) in edges.iter().enumerate() {
        words[header + shape.points + i] = words.len() as u32;
        let [start, end] = edge.endpoints.map(|index| index as u32);
        words.extend([start, end, i as u32, 1, u32::from(edge.circle)]);
        for n in edge.coefficients {
            put_rational(&mut words, n);
        }
    }
    for (i, edge) in edges.iter().enumerate() {
        words[header + shape.points + shape.edges + i] = words.len() as u32;
        words.push(1);
        for point in edge.endpoints.map(|index| points[index]) {
            put_point(&mut words, point);
        }
        words.extend([edge.source as u32, 0]);
    }
    words
}

fn put_point(words: &mut Vec<u32>, point: [i32; 2]) {
    for n in point {
        words.push(0);
        put_rational(words, n);
    }
}

fn put_rational(words: &mut Vec<u32>, n: i32) {
    match n.cmp(&0) {
        core::cmp::Ordering::Equal => words.extend([0, 0, 1, 1]),
        core::cmp::Ordering::Less => words.extend([2, 1, 1, n.unsigned_abs(), 1]),
        core::cmp::Ordering::Greater => words.extend([1, 1, 1, n.unsigned_abs(), 1]),
    }
}
