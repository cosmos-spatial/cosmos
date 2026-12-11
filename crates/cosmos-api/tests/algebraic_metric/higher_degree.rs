use super::*;

const L: i32 = 1_000_000;

fn capsule(a: [i32; 2], b: [i32; 2], v: [i32; 2]) -> [DirectedFragment; 4] {
    let shift = |[x, y]: [i32; 2], s| [x + s * v[0], y + s * v[1]];
    let [a0, b0, b1, a1] = [shift(a, -1), shift(b, -1), shift(b, 1), shift(a, 1)];
    [line(a0, b0), DirectedFragment::Arc { start: b0, end: b1, center: b, direction: Counterclockwise },
        line(b1, a1), DirectedFragment::Arc { start: a1, end: a0, center: a, direction: Counterclockwise }]
}

#[test]
fn algebraic_boolean_eighth_degree_endpoint_to_another_algebraic_disk() {
    let a = capsule([-10 * L, 10 * L], [0, 0], [L, L]);
    let b = capsule([4 * L, 0], [24 * L, -10 * L], [L, 2 * L]);
    let source = Region::from_directed_boundaries(&[&a, &b]).unwrap();
    let wide = AlgebraicRegion::offset_region(&source, L as u32).unwrap();
    let mask = Region::rectangle([L, -3 * L], [2 * L, 0]).unwrap();
    let rest = AlgebraicRegion::difference((&mask, &wide)).unwrap();
    let pad = disk([2 * L, L], L / 4, Counterclockwise);
    let pad = Region::from_directed_boundaries(&[&pad]).unwrap();
    let pad = AlgebraicRegion::offset_region(&pad, 0).unwrap();
    drop((wide, source, mask));
    assert!(rest.try_to_region().unwrap().is_none());
    let out = measure(Geo::Region(&rest), Geo::Region(&pad));
    drop((rest, pad));
    // Ux/L=(13+2√2−2√5)/8，Uy/L=−√(−5+76√2+52√5+8√10)/8。
    // 从 P=(2L,L) 到两段下半圆的平方距分别严格减、增，唯一最近点是 U。
    // 小圆盘净距 |P−U|−L/4，足点为 P+(U−P)(L/4)/|U−P|。
    assert_eq!(out.distance_nm().compare_integer_nm(2_759_292).unwrap(), Greater);
    assert_eq!(out.distance_nm().compare_integer_nm(2_759_293).unwrap(), Less);
    let [x, y] = out.left();
    let [u, v] = out.right();
    between(x, 1_419_536, 1_419_537);
    between(y, -1_952_779, -1_952_778);
    between(u, 1_951_777, 1_951_778);
    between(v, 754_694, 754_695);
}
