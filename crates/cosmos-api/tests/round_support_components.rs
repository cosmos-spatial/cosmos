use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ClearanceSupport, DirectedFragment, Disk,
    ErrorCode, ErrorStage, Point, RawPoint32, RoundSupport, disk_contacts, round_support_clearances,
    RoundSupportConnectivity::{Closed, UnionInterior}, round_support_components,
    round_support_components_with_cancel, round_support_interior_components,
    round_support_interior_components_with_cancel, round_support_contacts, RoundSupportComponents,
    RegionComponentKind, RegionIntersectionDimension::{Area, Curve}, union_disks,
};
use core::mem::size_of_val;

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn disk(x: i32, y: i32, d: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(p(x, y)), diameter_nm: d }
}
fn ring(x: i32, r: i32, d: u32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Circle { center: p(x, 0), through: p(x + r, 0) }, diameter_nm: d,
    }
}

#[test]
fn two_single_point_contacts_connect_the_chain_but_not_the_disk_in_the_hole() {
    let items = [disk(6, 0, 3), disk(2, 0, 0), ring(0, 10, 1), disk(0, 0, 1), disk(3, 0, 3), disk(0, 0, 3)];
    let answer = round_support_components(&items);
    assert!(answer.is_ok(), "相切链、空出现和孔中材料必须按原号分组");
    let groups = answer.unwrap();
    assert_eq!((groups.source_count(), groups.material_count(), groups.component_count()), (6, 5, 2));
    let reps: Vec<_> = (0..=items.len()).map(|i| groups.representative(i)).collect();
    assert_eq!(reps, [Some(0), None, Some(2), Some(0), Some(0), Some(0), None]);
    let mut edges: Vec<_> = groups.witnesses().collect();
    edges.sort_unstable();
    assert_eq!(edges, [[0, 4], [3, 5], [4, 5]]);
}

fn fragment(f: DirectedFragment, diameter_nm: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Fragment(f), diameter_nm }
}

// 仅供小批测试。按完整无向图求传递闭包，不采用成员环或并查父链。
fn reachable(items: &[RoundSupport], edges: &[[u32; 2]]) -> Vec<Vec<bool>> {
    let n = items.len();
    let mut graph = vec![vec![false; n]; n];
    for (i, item) in items.iter().enumerate() { graph[i][i] = item.diameter_nm > 0; }
    for &[a, b] in edges {
        graph[a as usize][b as usize] = true;
        graph[b as usize][a as usize] = true;
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if graph[i][k] && graph[k][j] { graph[i][j] = true; }
            }
        }
    }
    graph
}

fn check_graph(items: &[RoundSupport], edges: &[[u32; 2]]) {
    let result = round_support_components(items).unwrap();
    assert_eq!(result.connectivity(), Closed);
    verify_partition(items, edges, &result);
}

fn check_interior(items: &[RoundSupport]) {
    let graph = round_support_contacts(items).unwrap();
    let edges: Vec<_> = graph.iter().filter(|r| matches!(r.dimension, Area | Curve)).map(|r| r.indices).collect();
    let result = round_support_interior_components(items).unwrap();
    assert_eq!(result.connectivity(), UnionInterior);
    verify_partition(items, &edges, &result);
}

fn verify_partition(items: &[RoundSupport], edges: &[[u32; 2]], result: &RoundSupportComponents) {
    let witnesses: Vec<_> = result.witnesses().collect();
    assert!(witnesses.iter().all(|e| e[0] < e[1] && edges.contains(e)));
    let expected = reachable(items, edges);
    assert_eq!(reachable(items, &witnesses), expected);
    let mut groups = 0;
    for (i, row) in expected.iter().enumerate() {
        let first = row.iter().position(|&v| v);
        assert_eq!(result.representative(i), first.map(|v| v as u32));
        groups += usize::from(first == Some(i));
    }
    let count = items.iter().filter(|item| item.diameter_nm > 0).count();
    assert_eq!(result.source_count(), items.len());
    assert_eq!(result.material_count(), count);
    assert_eq!(result.component_count(), groups);
    // 每棵树覆盖全部对应顶点且总边数最少，不能含重复边或环。
    assert_eq!(witnesses.len(), count - groups);
    assert_eq!(result.cost().borrowed_bytes, size_of_val(items) as u64);
    assert_eq!(result.representative(usize::MAX), None);
}

#[test]
fn an_interior_crossing_and_arc_side_are_found_even_with_all_caps_apart() {
    let right = fragment(DirectedFragment::Arc {
        start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise,
    }, 1);
    let vertical = fragment(DirectedFragment::Segment { start: [8, -4], end: [8, 4] }, 1);
    let horizontal = fragment(DirectedFragment::Segment { start: [6, 0], end: [12, 0] }, 1);
    // 左侧圆盘只在被排除的半圆上。横段左端盘与圆弧内点外切。横竖段在内部相交。
    let items = [vertical, disk(-5, 0, 1), right, horizontal, ring(0, 2, 2)];
    check_graph(&items, &[[0, 3], [2, 3]]);
}

#[test]
fn shuffled_mixed_inputs_match_the_full_zero_distance_graph() {
    let mut items = [
        ring(0, 8, 2), disk(-7, 0, 2), disk(0, 0, 1), ring(0, 5, 1),
        disk(99, 1, 3), disk(0, 0, 0), ring(0, 8, 2), ring(20, 8, 4),
        fragment(DirectedFragment::Segment { start: [1, 1], end: [3, 1] }, 2),
        fragment(DirectedFragment::Arc {
            start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise,
        }, 3),
        disk(101, 1, 1), ring(-10, 3, 1), ring(100, 9, 2), disk(100, 1, 0),
    ];
    for _ in 0..4 {
        let contacts = round_support_clearances(&items, &items, 0).unwrap();
        let edges: Vec<_> = contacts.iter().filter(|e| e.left_index < e.right_index)
            .map(|e| [e.left_index, e.right_index]).collect();
        check_graph(&items, &edges);
        check_interior(&items);
        items.rotate_left(3);
    }
}

#[test]
fn disk_subsets_match_independent_contacts_including_extreme_diameters() {
    let mut disks: Vec<_> = (0..40).map(|i| Disk {
        center: p((i * 13) % 29, (i * 7) % 17), diameter_nm: (i % 7) as u32,
    }).collect();
    for step in 0..2 {
        if step == 1 {
            let m = 1_000_000_000;
            disks.push(Disk { center: p(-m, -m), diameter_nm: u32::MAX });
            disks.push(Disk { center: p(m, m), diameter_nm: u32::MAX });
        }
        let items: Vec<_> = disks.iter().map(|d| RoundSupport {
            support: ClearanceSupport::Point(d.center), diameter_nm: d.diameter_nm,
        }).collect();
        let edges: Vec<_> = disk_contacts(&disks).unwrap().iter().map(|h| h.indices.map(|i| i as u32)).collect();
        check_graph(&items, &edges);
    }
}

#[test]
fn sparse_input_keeps_every_singleton_and_repeated_sources_need_only_a_tree() {
    let sparse: Vec<_> = (0..512).map(|i| ring(i * 80, 6, 3)).collect();
    let singles = round_support_components(&sparse).unwrap();
    assert_eq!(singles.component_count(), sparse.len());
    assert_eq!(singles.witnesses().len(), 0);
    assert!((0..512).all(|i| singles.representative(i) == Some(i as u32)));

    let dense = {
        let repeated = vec![ring(0, 5, 1); 4096];
        round_support_components(&repeated).unwrap()
    };
    assert_eq!(dense.component_count(), 1);
    assert_eq!(dense.witnesses().len(), 4095);
    assert!((0..4096).all(|i| dense.representative(i) == Some(0)));
}

#[test]
fn empty_invalid_and_cancelled_inputs_keep_their_own_meaning() {
    check_graph(&[], &[]);
    check_interior(&[]);
    check_interior(&[ring(0, 4, 0), disk(1, 0, 1)]);
    check_interior(&[disk(0, 0, 0)]);
    check_graph(&[ring(0, 4, 0); 3], &[]);
    check_graph(&[disk(4, 2, 0), ring(8, 4, 1)], &[]);
    let items = [disk(0, 0, 0), ring(7, 0, 0)];
    let err = round_support_components(&items).err().unwrap();
    assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(1)));
    let err = round_support_interior_components(&items).err().unwrap();
    assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    let err = round_support_interior_components_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let err = round_support_components_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn a_shared_side_joins_open_material_but_a_single_tangent_point_does_not() {
    let stripe = |y| fragment(DirectedFragment::Segment { start: [0, y], end: [8, y] }, 3);
    let items = [stripe(0), stripe(3), disk(11, 3, 3)];
    let closed = round_support_components(&items).unwrap();
    assert_eq!((closed.connectivity(), closed.component_count()), (Closed, 1));
    let answer = round_support_interior_components(&items);
    assert!(answer.is_ok(), "必须按先取并再取内部的分量区分侧接触和孤立相切");
    let groups = answer.unwrap();
    assert_eq!((groups.connectivity(), groups.component_count()), (UnionInterior, 2));
    assert_eq!([0, 1, 2].map(|i| groups.representative(i)), [Some(0), Some(0), Some(2)]);
    assert!(groups.witnesses().eq([[0, 1]]));
}

#[test]
fn a_tangent_cap_does_not_rule_out_a_shared_side_and_an_alternate_connection() {
    // 前段尾盘、后段首盘只在一点相切，实际两段侧边重合 8 nm。
    let a = fragment(DirectedFragment::Segment { start: [0, 0], end: [8, 0] }, 3);
    let b = fragment(DirectedFragment::Segment { start: [8, 3], end: [0, 3] }, 3);
    let touch = disk(11, 0, 3);
    let bridge = disk(10, 0, 3);
    let items = [a, b, touch, bridge];
    let result = round_support_interior_components(&items).unwrap();
    assert_eq!(result.component_count(), 1);
    assert!(!result.witnesses().any(|edge| edge == [0, 2]));
    check_interior(&items);
    check_interior(&items[..3]);
}

#[test]
fn an_entire_radial_seam_connects_but_two_isolated_touches_do_not() {
    let right = fragment(DirectedFragment::Arc {
        center: [0, 0], start: [0, -5], end: [0, 5], direction: Counterclockwise,
    }, 3);
    let left = fragment(DirectedFragment::Arc {
        center: [0, 0], start: [0, 8], end: [0, -8], direction: Counterclockwise,
    }, 3);
    let input = [right, left, ring(0, 8, 3)];
    assert_eq!(round_support_components(&input[..2]).unwrap().component_count(), 1);
    assert_eq!(round_support_interior_components(&input[..2]).unwrap().component_count(), 2);
    let groups = round_support_interior_components(&input).unwrap();
    assert_eq!(groups.component_count(), 1);
    assert!(groups.witnesses().all(|[_, j]| j == 2));
    check_interior(&input);
    // 内圈加宽至自身半径，圆心也属于并集内部。与外圈共享整个圆周。
    let filled = [ring(0, 3, 6), ring(0, 8, 4)];
    assert_eq!(round_support_interior_components(&filled).unwrap().component_count(), 1);
}

#[test]
fn interior_count_matches_regular_disk_union_with_a_hole_and_an_island() {
    let base = |x, y, diameter_nm| Disk { center: p(x, y), diameter_nm };
    for disks in [
        vec![base(0, 0, 3), base(3, 0, 3), base(6, 0, 3)],
        vec![base(0, 0, 3), base(3, 0, 3), base(2, 0, 3), base(0, 0, 3)],
        vec![base(-5, 0, 8), base(5, 0, 8), base(0, -5, 8), base(0, 5, 8), base(0, 0, 1)],
    ] {
        let region = union_disks(&disks).unwrap();
        let n = (0..region.component_count()).filter(|&i| {
            region.component(i).unwrap().kind == RegionComponentKind::Interior
        }).count();
        let items: Vec<_> = disks.iter().map(|d| disk(d.center.x(), d.center.y(), d.diameter_nm)).collect();
        let groups = round_support_interior_components(&items).unwrap();
        assert_eq!(groups.component_count(), n);
        check_interior(&items);
    }
}
