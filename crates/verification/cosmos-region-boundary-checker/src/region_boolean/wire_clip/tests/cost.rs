use super::*;
use std::{hint::black_box, time::Instant};

const EDGES: i32 = 24;

fn sample(analytic: bool) -> (PublishedSupport, PublishedRegion) {
    if analytic {
        let circles: Vec<_> = (0..EDGES).map(|index| {
            let x = 12 * index;
            let [left, right] = [[x - 5, 0], [x + 5, 0]];
            [[left, right], [right, left]].map(|[start, end]| DirectedFragment::Arc {
                start, end, center: [x, 0], direction: Counterclockwise,
            })
        }).collect();
        let rows: Vec<_> = circles.iter().map(|circle| circle.as_slice()).collect();
        (wire(&rows, true), rectangle(-8, 3, 12 * EDGES, 8))
    } else {
        let segments: Vec<_> = (0..EDGES).map(|index| [line([12 * index, -8], [12 * index, 8])]).collect();
        let rows: Vec<_> = segments.iter().map(|segment| segment.as_slice()).collect();
        (wire(&rows, false), rectangle(-8, 3, 12 * EDGES, 6))
    }
}

#[test]
#[ignore = "单线程 Release 测量，输入预先发布"]
fn compare_straight_and_analytic_clip_phases() {
    for analytic in [false, true] {
        let (wire, area) = sample(analytic);
        let expected = intersect_published_wire_region_ordinary(&wire, &area, TOKEN, 0).unwrap();
        assert_eq!((expected.0.edge_count(), expected.1.point_count()), (EDGES as usize, 0));
        let mut total = Vec::new();
        let mut material = Vec::new();
        let mut output = Vec::new();
        let mut peak = 0;
        for _ in 0..11 {
            let start = Instant::now();
            let ledger = ledger(black_box(&wire), black_box(&area), 0).unwrap();
            let execution = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
            let prepared = execution.with_wire_material(&wire, &area, |embedding, checked, split, bits| {
                material.push(start.elapsed().as_nanos());
                let selecting = Instant::now();
                let prepared = prepare_wire_region_intersection(embedding, checked, split, bits[0], &ledger, TOKEN)?;
                output.push(selecting.elapsed().as_nanos());
                Ok(prepared)
            }).unwrap();
            let result = prepared.finish(TOKEN).unwrap();
            total.push(start.elapsed().as_nanos());
            peak = peak.max(ledger.snapshot().high_water);
            assert_eq!((result.0.edge_count(), result.1.point_count()), (EDGES as usize, 0));
            drop(black_box(result));
        }
        println!("解析弧={analytic}, 原边={}, 材料边={}, 结果边={EDGES}, 峰值={peak} B",
            wire.edge_count(), area.edge_count());
        println!("逐次纳秒 总 {total:?} 到已检材料 {material:?} 选取与冻结 {output:?}");
        for samples in [&mut total, &mut material, &mut output] { samples.sort_unstable(); }
        println!("中位纳秒 总={} 到已检材料={} 选取与冻结={}", total[5], material[5], output[5]);
    }
}
