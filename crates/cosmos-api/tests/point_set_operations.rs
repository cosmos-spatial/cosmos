use std::{collections::BTreeSet, time::Instant};

use cosmos_api::{
    CancellationState, ErrorCode, ErrorStage, PointSet, RawPoint32, RawPoint64, Result,
    create_point_set_i32, create_point_set_i64, difference_point_sets,
    difference_point_sets_with_cancellation, intersect_point_sets,
    intersect_point_sets_with_cancellation, symmetric_difference_point_sets,
    symmetric_difference_point_sets_with_cancellation, unite_point_sets,
    unite_point_sets_with_cancellation,
};

type SetOperation = fn(&PointSet, &PointSet) -> Result<PointSet>;

fn coordinates(set: &PointSet) -> impl ExactSizeIterator<Item = (i32, i32)> + '_ {
    set.iter().map(|p| (p.x(), p.y()))
}

fn raw32(points: &[(i32, i32)]) -> Vec<RawPoint32> {
    points.iter().map(|&(x, y)| RawPoint32::new(x, y)).collect()
}

#[test]
fn point_set_operations_preserve_signed_order_and_direction() {
    let a = create_point_set_i32(&raw32(&[
        (0, 3), (-1_000_000_000, 1_000_000_000), (0, -2), (2, 0), (0, -2),
    ])).unwrap();
    let b = create_point_set_i64(&[
        RawPoint64::new(1_000_000_000, -1_000_000_000), RawPoint64::new(0, -2),
        RawPoint64::new(-1_000_000_000, 1_000_000_000), RawPoint64::new(-1, -1),
        RawPoint64::new(0, 0),
    ]).unwrap();
    let overlap = [(-1_000_000_000, 1_000_000_000), (0, -2)];
    let left_only = [(0, 3), (2, 0)];
    let right_only = [(-1, -1), (0, 0), (1_000_000_000, -1_000_000_000)];
    let both = intersect_point_sets(&a, &b).unwrap();
    let left = difference_point_sets(&a, &b).unwrap();
    let right = difference_point_sets(&b, &a).unwrap();
    let xor = symmetric_difference_point_sets(&a, &b).unwrap();
    let union = unite_point_sets(&a, &b).unwrap();
    drop((a, b));

    assert!(coordinates(&both).eq(overlap));
    assert!(coordinates(&left).eq(left_only));
    assert!(coordinates(&right).eq(right_only));
    assert!(coordinates(&xor).eq([(-1, -1), (0, 0), (0, 3), (2, 0), (1_000_000_000, -1_000_000_000)]));
    assert!(coordinates(&union).eq([
        (-1_000_000_000, 1_000_000_000), (-1, -1), (0, -2), (0, 0), (0, 3),
        (2, 0), (1_000_000_000, -1_000_000_000),
    ]));
    assert!(difference_point_sets(&union, &xor).unwrap() == both);
}

#[test]
fn empty_and_shared_storage_follow_all_four_set_laws() {
    let empty = PointSet::default();
    let a = create_point_set_i32(&raw32(&[(0, -8), (10, 7)])).unwrap();
    let same_storage = a.try_clone().unwrap();
    let same_points = create_point_set_i32(&raw32(&[(10, 7), (0, -8)])).unwrap();
    for b in [&a, &same_storage, &same_points] {
        assert!(unite_point_sets(&a, b).unwrap() == a);
        assert!(intersect_point_sets(&a, b).unwrap() == a);
        assert!(difference_point_sets(&a, b).unwrap().is_empty());
        assert!(symmetric_difference_point_sets(&a, b).unwrap().is_empty());
    }
    assert!(unite_point_sets(&empty, &a).unwrap() == a);
    assert!(intersect_point_sets(&a, &empty).unwrap().is_empty());
    assert!(difference_point_sets(&empty, &a).unwrap().is_empty());
    assert!(difference_point_sets(&a, &empty).unwrap() == a);
    assert!(symmetric_difference_point_sets(&a, &empty).unwrap() == a);
    for op in [
        unite_point_sets as SetOperation, intersect_point_sets, difference_point_sets,
        symmetric_difference_point_sets,
    ] {
        assert!(op(&empty, &empty).unwrap().is_empty());
    }
}

#[test]
fn public_cancellation_is_observed_even_on_provably_empty_results() {
    let empty = PointSet::default();
    let a = create_point_set_i32(&raw32(&[(0, -8), (10, 7)])).unwrap();
    let state = CancellationState::new();
    assert!(unite_point_sets_with_cancellation(&empty, &a, &state).unwrap() == a);
    state.request_cancel();
    for output in [
        unite_point_sets_with_cancellation(&empty, &empty, &state),
        intersect_point_sets_with_cancellation(&empty, &a, &state),
        difference_point_sets_with_cancellation(&a, &a, &state),
        symmetric_difference_point_sets_with_cancellation(&a, &a, &state),
    ] {
        let error = output.err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert_eq!(error.stage, Some(ErrorStage::InputValidation));
        assert_eq!(error.input_index, None);
    }
    assert!(coordinates(&a).eq([(0, -8), (10, 7)]));
}

#[test]
fn point_set_operations_match_an_independent_finite_set_oracle() {
    let domain = [(-2, 0), (0, -4), (0, 0), (4, -2), (4, 9)];
    let inputs: Vec<_> = (0..1 << domain.len()).map(|mask| {
        let rows: Vec<_> = domain.into_iter().rev().enumerate()
            .filter_map(|(index, point)| (mask & (1 << index) != 0).then_some(point))
            .collect();
        (create_point_set_i32(&raw32(&rows)).unwrap(), rows.into_iter().collect::<BTreeSet<_>>())
    }).collect();
    for (a, raw_a) in &inputs {
        for (b, raw_b) in &inputs {
            assert!(coordinates(&unite_point_sets(a, b).unwrap()).eq(raw_a.union(raw_b).copied()));
            assert!(coordinates(&intersect_point_sets(a, b).unwrap()).eq(raw_a.intersection(raw_b).copied()));
            assert!(coordinates(&difference_point_sets(a, b).unwrap()).eq(raw_a.difference(raw_b).copied()));
            assert!(coordinates(&symmetric_difference_point_sets(a, b).unwrap())
                .eq(raw_a.symmetric_difference(raw_b).copied()));
        }
    }
}

fn point_range(first: i32, last: i32) -> PointSet {
    let input: Vec<_> = (first..last).map(|x| RawPoint32::new(x, -3)).collect();
    create_point_set_i32(&input).unwrap()
}

#[test]
#[ignore = "具名 Release 结果容量专项"]
fn point_set_operation_limit_applies_to_known_result_size() {
    let a = point_range(-5_000_000, 1);
    let b = point_range(0, 5_000_000);
    assert_eq!(a.len() + b.len(), 10_000_001);
    let common = intersect_point_sets(&a, &b).unwrap();
    assert!(coordinates(&common).eq([(0, -3)]));
    let start = Instant::now();
    let union = unite_point_sets(&a, &b).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(union.len(), 10_000_000);
    assert!(coordinates(&union).eq((-5_000_000..5_000_000).map(|x| (x, -3))));
    drop((a, b));
    let extra = point_range(5_000_000, 5_000_001);
    let error = unite_point_sets(&union, &extra).err().unwrap();
    assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(error.stage, Some(ErrorStage::CandidateConstruction));
    assert_eq!(union.len(), 10_000_000);
    println!("合计 10,000,001 个输入点，10,000,000 点并集耗时 {elapsed:?}");
}

#[test]
#[ignore = "具名 Release 运行成本采样"]
fn point_set_operation_sample_release_cost() {
    for n in [100_000, 500_000] {
        let a = point_range(-n, 0);
        let b = point_range(-n/2, n/2);
        let cases = [
            ("并", unite_point_sets as SetOperation),
            ("交", intersect_point_sets),
            ("差", difference_point_sets),
            ("对称差", symmetric_difference_point_sets),
        ];
        for (name, op) in cases {
            let mut measurements = [std::time::Duration::ZERO; 5];
            for measurement in &mut measurements {
                let start = Instant::now();
                let result = op(&a, &b).unwrap();
                *measurement = start.elapsed();
                let expected = (-n..n/2).filter(|&x| {
                    let in_a = x < 0;
                    let in_b = x >= -n/2;
                    match name {
                        "并" => in_a || in_b,
                        "交" => in_a && in_b,
                        "差" => in_a && !in_b,
                        "对称差" => in_a != in_b,
                        _ => unreachable!(),
                    }
                }).map(|x| (x, -3));
                assert!(coordinates(&result).eq(expected));
            }
            measurements.sort_unstable();
            println!("{name}，每侧 {n} 点，5 次中位 {:?}，范围 {:?}～{:?}",
                     measurements[2], measurements[0], measurements[4]);
        }
    }
}
