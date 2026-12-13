use super::{arc, closed, segment};
use cosmos_api::{ArcDirection::Counterclockwise, DirectedFragment, ErrorCode, FillRule, Region, symmetric_difference};
use std::{hint::black_box, time::Instant};

#[test]
#[ignore = "单机定量测量，使用 Release 和单测试线程"]
fn release_public_contour_construction_cost() {
    fn time(input: &[&[DirectedFragment]], rule: Option<FillRule>) -> (usize, u128) {
        let start = Instant::now();
        let region = match rule {
            None => Region::from_directed_boundaries(black_box(input)),
            Some(rule) => Region::from_filled_contours(black_box(input), rule),
        }.unwrap();
        let ns = start.elapsed().as_nanos();
        (black_box(region.edge_count()), ns)
    }

    let triangle = closed([[0, 0], [4_000, 0], [1_000, 3_000]]);
    let cap = |x| [
        segment([x-3_000, 0], [x+3_000, 0]),
        arc([x+3_000, 0], [x-3_000, 0], [x, 0], Counterclockwise),
    ];
    let one_cap = cap(0);
    let batch: Vec<_> = (0..16).map(|i| cap(i*7_000)).collect();
    let batch: Vec<_> = batch.iter().map(|c| &c[..]).collect();
    for (name, input) in [
        ("不规则三角形", &[&triangle[..]][..]),
        ("线弧半圆", &[&one_cap[..]][..]),
        ("十六个分离线弧轮廓", &batch[..]),
    ] {
        let strict = Region::from_directed_boundaries(input).unwrap();
        let fill = Region::from_filled_contours(input, FillRule::NonZero).unwrap();
        assert_eq!(symmetric_difference(&strict, &fill).unwrap().edge_count(), 0);
        let edges = strict.edge_count();
        drop((strict, fill));
        let selected = Some(FillRule::NonZero);
        for pass in 0..10 {
            let (a, b) = if pass % 2 == 0 {
                (time(input, None), time(input, selected))
            } else {
                let b = time(input, selected);
                (time(input, None), b)
            };
            assert_eq!((a.0, b.0), (edges, edges));
            println!("COSMOS_COST {name} {pass} {} {edges} {} {}", input.len(), a.1, b.1);
        }
    }

    let bows: Vec<_> = (0..16).map(|i| {
        let x = i * 10_000;
        closed([[x, 0], [x+4_000, 4_000], [x, 4_000], [x+4_000, 0]])
    }).collect();
    let bows: Vec<_> = bows.iter().map(|c| &c[..]).collect();
    let rule = FillRule::EvenOdd;
    assert_eq!(Region::from_directed_boundaries(&bows).err().unwrap().code, ErrorCode::CandidateRejected);
    let filled = Region::from_filled_contours(&bows, rule).unwrap();
    assert_eq!((filled.point_count(), filled.edge_count(), filled.walk_count()), (80, 96, 32));
    // 每个蝴蝶结正则化为两个底长 4000 nm、高 2000 nm 的三角形。
    let coordinate = |id| filled.point(id).unwrap().0.map(|value| {
        assert!(value.radical().is_none());
        let exact = value.center();
        assert_eq!(exact.denominator_limbs(), [1]);
        match exact.numerator_limbs() {
            [] => 0,
            &[word] => i64::from(word),
            _ => panic!("样本坐标须为单字非负整数"),
        }
    });
    let twice_area: i64 = (0..filled.edge_count()).map(|id| {
        let [[x, y], [u, v]] = filled.edge(id).unwrap().endpoints.map(coordinate);
        x * v - y * u
    }).sum();
    assert_eq!(twice_area, 16 * 2 * 4_000 * 2_000);
    drop(filled);
    for pass in 0..10 {
        let (edges, elapsed) = time(&bows, Some(rule));
        assert_eq!(edges, 96);
        println!("COSMOS_FILL_ONLY 十六个自交蝴蝶结 {pass} 16 64 {edges} {elapsed}");
    }
}
