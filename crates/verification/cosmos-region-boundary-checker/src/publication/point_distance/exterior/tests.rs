use super::*;
use crate::{DirectedFragment, publish_integer_contours};
use cosmos_runtime::LedgerState;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn rectangle([x, y]: [i32; 2], [u, v]: [i32; 2]) -> [DirectedFragment; 4] {
    let p = [[x,y], [u,y], [u,v], [x,v]];
    core::array::from_fn(|i| DirectedFragment::Segment { start: p[i], end: p[(i+1)%4] })
}

#[test]
fn exterior_box_strict_bound_retains_equality_and_certifies_source_directory() {
    let a = rectangle([0, 3], [4, 4]);
    let b = rectangle([5, 0], [6, 1]);
    let c = rectangle([4, -5], [5, -4]);
    let source = publish_integer_contours(&[&a, &b, &c], None, TOKEN, 0).unwrap();
    let ledger = ResourceLedger::new(0, 2000, 200000, 200000).unwrap();
    let mut tree = Exterior::new(&source, Target::Material, &ledger, TOKEN).unwrap().unwrap();
    tree.verify(&source, Target::Material, &ledger, TOKEN).unwrap();
    let xy = [0, 0];
    let find = |bounds: [[i64; 2]; 2]| tree.nodes.as_slice().iter().enumerate().skip(tree.width)
        .find_map(|(slot, n)| n.filter(|n| n.bounds.axes() == bounds).map(|n| (slot, n.edge))).unwrap();
    let (slot, _) = find([[0, 4], [3, 3]]);
    let (_, equal) = find([[5, 5], [0, 1]]);
    let (_, diagonal) = find([[4, 5], [-4, -4]]);
    let seed = Seed { slot, upper: 25 };
    assert_eq!(tree.verify_seed(seed, xy).unwrap(), 25);
    for checked in [false, true] {
        let (mut seen, mut seen_diagonal) = (false, false);
        tree.emit(xy, seed.upper, checked, TOKEN, |edge| {
            seen |= edge == equal;
            seen_diagonal |= edge == diagonal;
            Ok(())
        }).unwrap();
        assert!(seen);
        assert_eq!(seen_diagonal, checked);
    }
    assert!(tree.verify_seed(Seed { upper: 24, ..seed }, xy).is_err());

    let root = tree.nodes.as_slice()[1].unwrap();
    let seed_bounds = tree.nodes.as_slice()[slot].unwrap().bounds;
    tree.nodes.as_mut_slice()[1] = Some(Node { bounds: seed_bounds, ..root });
    assert!(tree.verify(&source, Target::Material, &ledger, TOKEN).is_err());
    tree.nodes.as_mut_slice()[1] = Some(root);
    let copy = tree.nodes.as_slice()[tree.width].unwrap();
    tree.nodes.as_mut_slice()[tree.width + 1] = Some(copy);
    assert!(tree.verify(&source, Target::Material, &ledger, TOKEN).is_err());
    drop(tree);
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
}


#[test]
fn boundary_tree_rejects_a_true_hole_leaf_replaced_by_an_outer_leaf() {
    use cosmos_intersection::ArcDirection::Clockwise;
    let shell = rectangle([-8,-8], [8,8]);
    let arc = |start, end| DirectedFragment::Arc { start, end, center: [0, 0], direction: Clockwise };
    let hole = [arc([-2,0], [2,0]), arc([2,0], [-2,0])];
    let source = publish_integer_contours(&[&shell, &hole], None, TOKEN, 0).unwrap();
    let ledger = ResourceLedger::new(0, 2000, 200000, 200000).unwrap();
    assert!(Exterior::new(&source, Target::Material, &ledger, TOKEN).unwrap().is_none());
    let mut tree = Exterior::new(&source, Target::Boundary, &ledger, TOKEN).unwrap().unwrap();
    tree.verify(&source, Target::Boundary, &ledger, TOKEN).unwrap();
    let leaves = tree.nodes.as_mut_slice();
    let hole_slot = (tree.width..leaves.len()).find(|&i| leaves[i].is_some_and(|n| {
        source.edge(n.edge).unwrap().right_component != 0
    })).unwrap();
    let outer = leaves[tree.width..].iter().flatten().find(|n| source.edge(n.edge).unwrap().right_component == 0)
        .copied().unwrap();
    // 保持叶总数，故必须核对真实边号唯一性才能发现被替换的孔边。
    leaves[hole_slot] = Some(outer);
    assert_eq!(tree.verify(&source, Target::Boundary, &ledger, TOKEN).unwrap_err().code,
        cosmos_foundation::ErrorCode::CandidateRejected);
    drop(tree);
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
}
