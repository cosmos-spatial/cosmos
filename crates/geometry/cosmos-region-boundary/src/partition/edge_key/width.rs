//! 双侧规划所需的精确有理分量位长，读取已有描述，不扫描幅值。

use cosmos_intersection::FragmentIntersectionPoint;
use cosmos_numeric::RationalRef;

fn rational_bits(value: &RationalRef<'_, '_>) -> u64 {
    value.numerator().magnitude().bit_len().max(value.denominator().bit_len())
}

fn coordinate_bits(center: &RationalRef<'_, '_>, radicand: Option<&RationalRef<'_, '_>>) -> u64 {
    rational_bits(center).max(radicand.map_or(1, rational_bits))
}

pub(super) fn rational_triple_bits([a, b, c]: [&RationalRef<'_, '_>; 3]) -> u64 {
    rational_bits(a).max(rational_bits(b)).max(rational_bits(c))
}

pub(crate) fn point_bits(point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>) -> u64 {
    let [x, y] = match point {
        FragmentIntersectionPoint::Input(point) => [point.x, point.y].map(|value| {
            coordinate_bits(value.center(), value.radicand())
        }),
        FragmentIntersectionPoint::Constructed(point) => [point.x(), point.y()].map(|value| {
            let (center, radical) = value.components();
            coordinate_bits(center, radical.map(|(_, radicand)| radicand))
        }),
    };
    x.max(y)
}
