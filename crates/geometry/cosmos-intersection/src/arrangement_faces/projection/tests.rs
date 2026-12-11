extern crate std;

use super::{build_tree, partition, tree};
use crate::{arrangement_faces::geometry::rational, segment_workspace::comparison};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_numeric::{
    QuadraticBranch::Negative, RadicalRef, compare_bound_radical, compare_radical,
    create_rational_from_i128, quadratic_comparison_capacity,
};
use core::cmp::Ordering::Less;
use std::vec;
use std::vec::Vec;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn tree_nodes_and_closed_queries_match_direct_interval_enumeration() {
    for n in 0usize..=6 {
        let width = if n == 0 { 0 } else { n.next_power_of_two() };
        let lowers: Vec<_> = (0..n).map(|edge| (edge % 3) as i32 - 3).collect();
        let mut low: Vec<_> = (0..n).rev().collect();
        low.sort_by_key(|&edge| lowers[edge]);
        let mut nodes = vec![usize::MAX; 2 * width];
        // 穷举高端取三个整数值的组合，保留上一轮的树节点作为下一轮的污染值。
        for mut code in 0..3usize.pow(n as u32) {
            let uppers: Vec<_> = (0..n)
                .map(|_| {
                    let height = (code % 3) as i32;
                    code /= 3;
                    height
                })
                .collect();
            let mut high: Vec<_> = (0..n).collect();
            high.sort_by_key(|&edge| uppers[edge]);
            build_tree(&low, &high, &mut nodes, TOKEN, |a, b| Ok(uppers[a].cmp(&uppers[b])))
                .unwrap();
            if n == 0 {
                assert!(nodes.is_empty());
                continue;
            }
            assert_eq!(nodes[0], 0);
            for (node, &actual) in nodes.iter().enumerate().skip(1) {
                let layer = 1 << node.ilog2();
                let span = width / layer;
                let start = (node - layer) * span;
                let expected = low.iter().skip(start).take(span).map(|&edge| {
                    1 + uppers.iter().filter(|&&other| other < uppers[edge]).count()
                }).max().unwrap_or(0);
                assert_eq!(actual, expected, "边高 {uppers:?} 的节点 {node}");
            }
            for lower in -4..=3 {
                for upper in lower..=3 {
                    let first = high.iter().filter(|&&edge| uppers[edge] < lower).count() + 1;
                    let end = low.iter().filter(|&&edge| lowers[edge] <= upper).count();
                    let mut actual = Vec::new();
                    tree::overlapping(&nodes, [first, end], TOKEN, |leaf| {
                        actual.push(low[leaf]);
                        Ok(())
                    }).unwrap();
                    let expected: Vec<_> = low.iter().copied().filter(|&edge| {
                        lowers[edge] <= upper && uppers[edge] >= lower
                    }).collect();
                    assert_eq!(actual, expected, "边高 {uppers:?} 的闭查询 [{lower}, {upper}]");
                }
            }
        }
    }
}

#[test]
fn distinct_radicals_at_the_same_high_endpoint_share_a_closed_rank() {
    let [zero, half, four, nine_quarters, two, same, above] =
        [(0, 1), (1, 2), (4, 1), (9, 4), (2, 1), (-3, 2), (-5, 4)]
            .map(|(n, d)| create_rational_from_i128(n, d).unwrap());
    let [zero, half, four, nine_quarters, two, same, above] =
        [&zero, &half, &four, &nine_quarters, &two, &same, &above]
            .map(|r| r.as_ref(TOKEN).unwrap());
    // −√(9/4) 和 1/2−√4 都是 −3/2，数字表示和边号均不同。
    let heights = [
        rational(&two),
        RadicalRef::new(&zero, Negative, &nine_quarters).unwrap(),
        RadicalRef::new(&half, Negative, &four).unwrap(),
    ];
    let low = [1, 0, 2];
    let high = [2, 1, 0];
    let cap = quadratic_comparison_capacity(5).unwrap();
    let mut work = vec![u32::MAX; cap.amplitude_layout().capacity()];
    let mut nodes = [usize::MAX; 8];
    build_tree(&low, &high, &mut nodes, TOKEN, |a, b| {
        compare_bound_radical(heights[a], heights[b], comparison(&mut work, &cap), &cap, TOKEN)
    }).unwrap();
    assert_eq!(nodes, [0, 3, 3, 1, 1, 3, 1, 0]);
    for (bound, expected) in [(&same, &[1, 0, 2][..]), (&above, &[0][..])] {
        let first = partition(&high, |&edge| {
            Ok(compare_radical(heights[edge], rational(bound),
                comparison(&mut work, &cap), &cap, TOKEN)? == Less)
        }).unwrap();
        let mut actual = Vec::new();
        tree::overlapping(&nodes, [first + 1, low.len()], TOKEN, |leaf| {
            actual.push(low[leaf]);
            Ok(())
        }).unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn rank_comparison_error_and_cancellation_leave_slots_reusable() {
    let mut nodes = [usize::MAX; 8];
    let error = ErrorCode::InternalInvariantViolation;
    let low = [1, 2, 0];
    let high = [0, 1, 2];
    let failed = build_tree(&low, &high, &mut nodes, TOKEN, |a, b| {
        if a == 1 { Err(Error::new(error)) } else { Ok(a.cmp(&b)) }
    });
    assert_eq!(failed.unwrap_err().code, error);
    assert_eq!(&nodes[..3], &[1, 2, usize::MAX]);
    let stop = CancellationState::new();
    let cancelled = build_tree(&low, &high, &mut nodes, stop.token(), |a, b| {
        if b == 2 { stop.request_cancel(); }
        Ok(a.cmp(&b))
    });
    assert_eq!(cancelled.unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(&nodes[4..], &[usize::MAX; 4]);
    build_tree(&low, &high, &mut nodes, TOKEN, |a, b| Ok(a.cmp(&b))).unwrap();
    assert_eq!(nodes, [0, 3, 3, 1, 2, 3, 1, 0]);
}
