use cosmos_api::{
    AlgebraicBoundaryPiece::Segment, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicPointLocation::{Boundary, Exterior, Interior}, AlgebraicRegion, CancellationState,
    ConvexInset, ErrorCode, IntegerSign, Point, RawPoint32, Region, RegionGeometry, RegionRational,
    difference,
};
use std::{hint::black_box, time::Instant};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn rational(value: AlgebraicCoordinate) -> (i128, i128) {
    let (n, d) = if let Some((base, n, d)) = value.radical_quotient() {
        let s = d.isqrt();
        assert_eq!(s * s, d);
        (i128::from(base) * i128::from(s) + n, s)
    } else {
        let (base, weights, roots, d) = value.radical_sum().unwrap();
        let n = weights.into_iter().zip(roots).fold(base, |n, (w, d)| {
            let s = d.isqrt();
            assert!(w == 0 || s * s == d);
            n + i128::from(w) * i128::from(s)
        });
        (n, d)
    };
    let gcd = |mut a: u128, mut b: u128| {
        while b != 0 { (a, b) = (b, a % b); }
        a as i128
    };
    let g = gcd(n.unsigned_abs(), u128::from(d));
    (n / g, i128::from(d) / g)
}

fn pair(point: AlgebraicPoint) -> [(i128, i128); 2] { point.coordinates().map(rational) }
fn integer(point: AlgebraicPoint) -> [i128; 2] {
    pair(point).map(|(n, d)| { assert_eq!(d, 1); n })
}

fn segment(region: &AlgebraicRegion, i: usize) -> cosmos_api::AlgebraicSegment {
    let Some(Segment(piece)) = region.boundary_piece(i) else { panic!("需要精确线段"); };
    piece
}

fn ratio(value: RegionRational<'_>) -> (i128, i128) {
    let unpack = |words: &[u32]| words.iter().rev().fold(0i128, |n, &w| (n << 32) | i128::from(w));
    let n = unpack(value.numerator_limbs());
    (if matches!(value.sign(), IntegerSign::Negative) { -n } else { n }, unpack(value.denominator_limbs()))
}

#[test]
fn rotated_pythagorean_inset_and_algebraic_degeneracies() {
    let source = [p(0,0), p(12,16), p(-12,34), p(-24,18)];
    let inset = AlgebraicRegion::inset_convex_polygon(&source, 4).unwrap();
    assert_eq!(inset.boundary_piece_count(), 4);
    assert!((0..4).any(|i| segment(&inset,i).endpoints().into_iter().any(|p| pair(p) == [(-4,5),(28,5)])));
    let converted = inset.try_to_region().unwrap().unwrap();
    assert_eq!(converted.edge_count(), 4);
    assert!((0..converted.point_count()).any(|i| converted.point(i).unwrap().0.map(|v| ratio(v.center())) == [(-4,5),(28,5)]));
    assert!((0..converted.edge_count()).all(|i| matches!(converted.edge(i).unwrap().geometry, RegionGeometry::Segment { .. })));
    let ConvexInset::Segment(s) = AlgebraicRegion::inset_convex_polygon_ordinary(&source, 10).unwrap()
    else { panic!("斜置矩形内缩应坍缩成线段"); };
    assert_eq!(s.endpoints().map(integer), [[-10,20],[-2,14]]);
    assert!(matches!(AlgebraicRegion::inset_convex_polygon_ordinary(&source, 11).unwrap(), ConvexInset::Empty));
    let triangle = [p(0,0),p(4,0),p(0,3)];
    let ConvexInset::Point(center) = AlgebraicRegion::inset_convex_polygon_ordinary(&triangle, 1).unwrap()
    else { panic!("三角形内缩应坍缩为一点"); };
    assert_eq!(integer(center), [1,1]);
    let empty = AlgebraicRegion::inset_convex_polygon(&triangle, 1).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.locate(p(1,1)).unwrap(), Exterior);
    assert!(empty.try_to_region().unwrap().unwrap().is_empty());
}

#[test]
fn collapse_preserves_vertical_and_horizontal_segments() {
    for (w,h,expected) in [(2,4,[[1,1],[1,3]]), (4,2,[[1,1],[3,1]])] {
        let source = [p(0,0),p(w,0),p(w,h),p(0,h)];
        let ConvexInset::Segment(s) = AlgebraicRegion::inset_convex_polygon_ordinary(&source,1).unwrap()
        else { panic!("应保留闭线段"); };
        assert_eq!(s.endpoints().map(integer), expected);
        assert!(AlgebraicRegion::inset_convex_polygon(&source,1).unwrap().is_empty());
    }
    // 竖投影坍缩，存活斜支保留无理端点 (1, 1+√2)。
    let source = [p(0,0),p(2,2),p(2,5),p(0,5)];
    let ConvexInset::Segment(s) = AlgebraicRegion::inset_convex_polygon_ordinary(&source,1).unwrap()
    else { panic!("应保留一端为无理点的竖段"); };
    let [a,b] = s.endpoints();
    assert_eq!(integer(b), [1,4]);
    let [x,y] = a.coordinates();
    assert_eq!(rational(x), (1,1));
    let (base, weights, roots, d) = y.radical_sum().unwrap();
    let constant = base + weights.into_iter().zip(roots).filter(|&(_, root)| root == 1)
        .map(|(weight, _)| i128::from(weight)).sum::<i128>();
    assert_eq!((constant, d), (1, 1));
    assert!(weights.into_iter().zip(roots).any(|(weight, root)| weight == 1 && root == 2));
}

#[test]
fn only_surviving_nonzero_lines_constrain_conversion() {
    let shape = [p(0,0),p(20,0),p(20,19),p(19,20),p(0,20)];
    let one = AlgebraicRegion::inset_convex_polygon(&shape, 1).unwrap();
    assert_eq!(one.boundary_piece_count(), 5);
    assert!(one.try_to_region().unwrap().is_none());
    let two = AlgebraicRegion::inset_convex_polygon(&shape, 2).unwrap();
    assert_eq!(two.boundary_piece_count(), 4);
    let lowered = two.try_to_region().unwrap().unwrap();
    let expected = Region::rectangle([2,2],[18,18]).unwrap();
    assert!(difference(&lowered,&expected).unwrap().is_empty());
    assert!(difference(&expected,&lowered).unwrap().is_empty());
}

#[test]
fn vertex_has_real_fourth_degree_x_and_exact_p0_membership() {
    let shape = [p(-10,-10), p(0,0), p(5,10), p(-10,10)];
    let r = AlgebraicRegion::inset_convex_polygon(&shape, 1).unwrap();
    assert_eq!(r.boundary_piece_count(), 4);
    let find = |x: AlgebraicCoordinate| {
        let Some((base, weights, roots, d)) = x.radical_sum() else { return false; };
        let mut terms = [(roots[0],weights[0]),(roots[1],weights[1])];
        terms.sort_unstable();
        base == 0 && d == 1 && terms == [(2,1),(5,-1)]
    };
    assert!((0..4).any(|i| segment(&r,i).endpoints().into_iter().any(|p| find(p.coordinates()[0]))));
    assert!(r.try_to_region().unwrap().is_none());
    assert_eq!(r.locate(p(0,2)).unwrap(), Exterior);
    assert_eq!(r.locate(p(0,3)).unwrap(), Interior);
    assert_eq!(r.locate(p(-9,8)).unwrap(), Boundary);
}

#[test]
fn zero_reverse_subdivide_invalid_and_cancel() {
    let [w,h] = [7,9];
    let source = [p(w,h),p(w,3),p(w,0),p(0,0),p(0,h)];
    let zero = AlgebraicRegion::inset_convex_polygon(&source, 0).unwrap();
    let restored = zero.try_to_region().unwrap().unwrap();
    assert!(difference(&Region::rectangle([0,0],[w,h]).unwrap(),&restored).unwrap().is_empty());
    let r = AlgebraicRegion::inset_convex_polygon(&source, 1).unwrap();
    assert_eq!(r.boundary_piece_count(), 4);
    let star = [p(0,3),p(-2,-3),p(3,1),p(-3,1),p(2,-3)];
    assert_eq!(AlgebraicRegion::inset_convex_polygon(&star, 1).err().unwrap().code, ErrorCode::ContractMismatch);
    assert_eq!(AlgebraicRegion::inset_convex_polygon(&source, u32::MAX).unwrap().boundary_piece_count(), 0);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(AlgebraicRegion::inset_convex_polygon_with_cancel(&[],1,state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(r.try_to_region_with_cancel(state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert!(r.try_to_region().unwrap().is_some());
}

#[test]
#[ignore = "具名 Release 圆盘内缩测量"]
fn release_inset_cost() {
    let rect = [p(0,0),p(26_000_000,0),p(26_000_000,17_000_000),p(0,17_000_000)];
    let curved_normals = [p(-10,-10), p(0,0), p(5,10), p(-10,10)];
    for (name, source, r) in [("矩形", rect, 3_000_000), ("四次端点", curved_normals, 1)] {
        let mut times = [std::time::Duration::ZERO;11];
        for time in &mut times {
            let start = Instant::now();
            let inset = AlgebraicRegion::inset_convex_polygon(black_box(&source), r).unwrap();
            *time = start.elapsed();
            assert_eq!(inset.boundary_piece_count(), 4);
        }
        times.sort_unstable();
        println!("{name} 中位 {:.3} us", times[5].as_secs_f64()*1e6);
    }
    for n in [101i32, 1_001] {
        let source: Vec<_> = (-(n/2)..=(n/2)).map(|x| p(31*x, 37*x*x)).collect();
        let start = Instant::now();
        let inset = AlgebraicRegion::inset_convex_polygon(black_box(&source), 1).unwrap();
        println!("{n} 原角内缩 {:.3} ms，输出 {} 边", start.elapsed().as_secs_f64()*1000.0, inset.boundary_piece_count());
        assert!(inset.boundary_piece_count()>0);
    }
}
