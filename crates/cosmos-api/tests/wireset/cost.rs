use super::*;
use std::{hint::black_box, time::Instant};

#[test]
#[ignore = "Release 专项成本样本"]
fn release_wireset_operations_cost() {
    fn measure<R>(operation: impl Fn() -> R, check: impl Fn(&R)) -> u128 {
        let mut costs = [0; 7];
        for elapsed in &mut costs {
            let start = Instant::now();
            let result = black_box(operation());
            *elapsed = start.elapsed().as_micros();
            check(&result);
        }
        costs.sort_unstable();
        costs[3]
    }

    let first: Vec<_> = (0..256).map(|i| [line([0, 3*i], [16, 3*i])]).collect();
    let second: Vec<_> = (0..256).map(|i| [line([8, 3*i], [24, 3*i])]).collect();
    let first_rows: Vec<_> = first.iter().map(|row| open(row)).collect();
    let second_rows: Vec<_> = second.iter().map(|row| open(row)).collect();
    let construction = measure(|| WireSet::from_directed_contours(&first_rows).unwrap(), |r| assert_eq!(r.edge_count(), 256));
    let a = WireSet::from_directed_contours(&first_rows).unwrap();
    let b = WireSet::from_directed_contours(&second_rows).unwrap();
    let oracle = |r: &WireSet| {
        assert_eq!(r.edge_count(), 512);
        for i in 0..512 {
            let [p, q] = r.edge(i).unwrap().endpoints.map(|id| integer_point(r.point(id).unwrap()));
            assert_eq!(p[1], q[1]);
            assert!(matches!((p[0], q[0]), (0, 8) | (16, 24)));
        }
    };
    let xor = measure(|| black_box(&a).symmetric_difference(black_box(&b)).unwrap(), oracle);
    let staged = measure(|| {
        let left = black_box(&a).difference(black_box(&b)).unwrap();
        let right = b.difference(&a).unwrap();
        left.unite(&right).unwrap()
    }, oracle);
    println!("256 条/侧。构造 {construction} μs，原生对称差 {xor} μs，两差一并 {staged} μs。");
}
