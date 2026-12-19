//! 从应用输入独立列举小批邻居、规则及所有方向。测试只用仓库自造材料。
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    AlgebraicDistanceGeometry as G, CancellationState, ClearanceSupport, DirectedFragment, Disk,
    DistanceGeometry, ErrorCode, Point, RawPoint32, Region, RegionRef, RoundSupport, SceneObject,
    SceneRequirement::{self as Test, *}, SceneRule, difference, nearest_algebraic_points,
    query_scene, query_scene_with_cancel, relate_regions, union_disks, union_round_supports,
};

fn object<'a>(id: u64, value: impl Into<RegionRef<'a>>) -> SceneObject<'a> {
    SceneObject { id, material: value.into() }
}
fn all(requirement: Test) -> SceneRule { SceneRule { pair: None, requirement } }
fn rule(a: u32, b: u32, requirement: Test) -> SceneRule { SceneRule { pair: Some([a, b]), requirement } }
fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn disk(x: i32, y: i32, d: u32) -> Region {
    union_disks(&[Disk { center: point(x, y), diameter_nm: d }]).unwrap()
}
fn operand(r: RegionRef<'_>) -> G<'_> {
    match r {
        RegionRef::Ordinary(v) => DistanceGeometry::Region(v).into(),
        RegionRef::Algebraic(v) => G::Region(v),
    }
}

#[test]
fn board_pad_wire_and_hole_keep_all_neighbors_conflicts_and_exact_witnesses() {
    let rules = [
        all(Clearance(7)), rule(0, 3, Covers(2)), all(Disjoint), all(NoCommonInterior),
        rule(0, 3, Covers(3)), rule(3, 0, ContainsInInterior), rule(0, 1, Covers(0)),
        rule(0, 4, Covers(0)), rule(1, 2, Disjoint), rule(1, 2, Disjoint),
        rule(0, 3, ContainsInInterior), all(Clearance(0)), rule(4, 2, Disjoint),
    ];
    let report = {
        let board = difference(&Region::rectangle([0,0], [40,40]).unwrap(),
            &Region::rectangle([10,10], [30,30]).unwrap()).unwrap();
        let hole_pad = disk(20,20,8);
        let wire = union_round_supports(&[RoundSupport {
            support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [12,14], end: [28,14] }),
            diameter_nm: 4,
        }]).unwrap();
        let copper_pad = disk(5,20,6);
        let far = disk(100,20,4);
        let input = [object(500, &board), object(88, &hole_pad), object(5, &wire),
            object(77, &copper_pad), object(u64::MAX, &far)];
        let answer = query_scene(&input, &rules, 3).unwrap();
        let mut at = 0;
        for (i, a) in input.iter().enumerate() {
            for (j, b) in input.iter().enumerate().skip(i + 1) {
                let nearest = nearest_algebraic_points(operand(a.material), operand(b.material)).unwrap().unwrap();
                let order = |nm| nearest.distance_nm().compare_integer_nm(nm).unwrap();
                let matrix = relate_regions(a.material, b.material).unwrap();
                let direct = rules.iter().any(|r| r.pair.is_some_and(|ids| ids.contains(&(i as u32)) && ids.contains(&(j as u32))));
                if order(3) == Greater && order(7) != Less && !direct { continue; }
                let pair = answer.pair(at).unwrap();
                assert_eq!(pair.indices, [i as u32, j as u32]);
                assert_eq!(pair.ids, [a.id, b.id]);
                assert_eq!((pair.relation, pair.distance_order), (matrix, Some(order(3))));
                assert_eq!(pair.is_neighbor(), order(3) != Greater);
                let expected: &[u32] = match (i,j) {
                    (0,1) => &[0,6], (0,2) => &[0,2], (0,3) => &[0,2,3,4,5],
                    (0,4) => &[7], (1,2) => &[0,2,8,9], (2,3) => &[0], (2,4) => &[],
                    _ => panic!("多余的关系行"),
                };
                assert_eq!(pair.conflicts, expected);
                at += 1;
            }
        }
        assert_eq!((at, answer.pair_count(), answer.conflict_count()), (7,7,15));
        answer
    };
    assert_eq!(report.incident(2), Some(&[1,4,5,6][..]));
    assert_eq!(report.pair(4).unwrap().relation.touches(), true);
    assert_eq!(report.rule(5), Some(rules[5]));
    assert_eq!(report.object_id(4), Some(u64::MAX));
    assert!(report.nearest_boundaries(4).unwrap().is_none());
    let chord = report.nearest_boundaries(2).unwrap().unwrap();
    let tangent = report.nearest(4).unwrap().unwrap();
    let in_hole = report.nearest(0).unwrap().unwrap();
    drop(report);
    assert_eq!(chord.distance_nm().compare_integer_nm(2).unwrap(), Equal);
    assert_eq!(in_hole.distance_nm().compare_integer_nm(6).unwrap(), Equal);
    for p in [tangent.left(), tangent.right()] {
        assert_eq!(p[0].compare_integer(20).unwrap(), Equal);
        assert_eq!(p[1].compare_integer(16).unwrap(), Equal);
    }
}

#[test]
fn equality_aliases_reverse_enclosure_and_unnamed_empty_objects() {
    let (small, big, flush) = (disk(0,0,4), disk(0,0,10), disk(3,0,4));
    let empty = union_disks(&[]).unwrap();
    let input = [object(1,&small), object(2,&big), object(3,&small), object(0,&empty), object(4,&flush)];
    let rules = [rule(1,0,Covers(3)), rule(1,0,ContainsInInterior), rule(1,3,Covers(1)),
        rule(1,3,ContainsInInterior), rule(3,1,Covers(0)), rule(1,4,Covers(1)),
        rule(1,4,ContainsInInterior), rule(4,1,Covers(0))];
    let result = query_scene(&input, &rules, 0).unwrap();
    assert!(result.pair(0).unwrap().conflicts.is_empty());
    assert!(result.pair(1).unwrap().relation.same_set());
    let pairs = result.incident(3).unwrap();
    assert_eq!(pairs.len(), 1);
    let i = pairs[0] as usize;
    assert_eq!(result.pair(i).unwrap().conflicts, [3,4]);
    assert!(!result.pair(i).unwrap().is_neighbor());
    assert!(result.nearest(i).unwrap().is_none());
    assert_eq!(result.pair(i+1).unwrap().conflicts, [5,6,7]);
    assert!(result.pair(result.pair_count()).is_none());
    let none = query_scene(&[], &[all(Disjoint)], u64::MAX).unwrap();
    assert_eq!(none.pair_count(), 0);
    assert!(none.incident(0).is_none());
}

#[test]
fn irrational_annulus_and_extreme_limits_do_not_round_into_contact() {
    let ring = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: point(0,0), through: point(3,3) }, diameter_nm: 2,
    }]).unwrap();
    let pad = disk(0,0,2);
    let objects = [object(9,&ring),object(2,&pad)];
    let checks = [all(Clearance(2)), all(Clearance(3)), all(Clearance(u64::MAX)), all(Disjoint)];
    let report = query_scene(&objects, &checks, 2).unwrap();
    let row = report.pair(0).unwrap();
    assert_eq!(row.conflicts, [1,2]);
    assert!(!row.is_neighbor());
    let d = report.nearest(0).unwrap().unwrap();
    assert_eq!(d.distance_nm().compare_integer_nm(2).unwrap(), Greater);
    assert_eq!(d.distance_nm().compare_integer_nm(3).unwrap(), Less);
    assert!(query_scene(&objects, &[], u64::MAX).unwrap().pair(0).unwrap().is_neighbor());
}

#[test]
fn sparse_rows_share_x_and_only_closed_y_threshold_neighbors_survive() {
    let pads: Vec<_> = (0..96).map(|i| disk(0, i*20, 10)).collect();
    let input: Vec<_> = pads.iter().enumerate().map(|(i,p)| object(i as u64,p)).collect();
    let isolated = query_scene(&input, &[], 9).unwrap();
    assert_eq!((isolated.candidate_pairs(), isolated.pair_count()), (0,0));
    let chain = query_scene(&input, &[all(Clearance(10))], 10).unwrap();
    assert_eq!((chain.candidate_pairs(), chain.pair_count(), chain.conflict_count()), (95,95,0));
    for i in 0..95 {
        let row = chain.pair(i).unwrap();
        assert_eq!(row.distance_order, Some(Equal));
        assert_eq!(row.indices, [i as u32, i as u32 + 1]);
    }
}

#[test]
fn reject_invalid_ownership_scope_and_cancel_without_any_publication() {
    let a = disk(0,0,2);
    let one = object(5,&a);
    let invalid = |input: &[SceneObject<'_>], rules: &[SceneRule]| {
        assert_eq!(query_scene(input, rules, 1).err().unwrap().code, ErrorCode::ContractMismatch);
    };
    invalid(&[one,one], &[]);
    invalid(&[one], &[all(Covers(0))]);
    invalid(&[one], &[rule(0,0,Disjoint)]);
    invalid(&[one], &[rule(0,1,Clearance(1))]);
    let state = CancellationState::new();
    state.request_cancel();
    let e = query_scene_with_cancel(&[one], &[], 0, state.token()).err().unwrap();
    assert_eq!(e.code, ErrorCode::Cancelled);
}
