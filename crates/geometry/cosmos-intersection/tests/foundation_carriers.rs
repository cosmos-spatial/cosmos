#[allow(dead_code)]
mod overlap_support;

#[path = "foundation_carriers/carriers.rs"]
mod carriers;
#[path = "foundation_carriers/interpolation.rs"]
mod interpolation;
#[path = "foundation_carriers/three_circle.rs"]
mod three_circle;

use cosmos_foundation::CancellationToken;
use cosmos_intersection::{ExactCoordinate, ExactPoint};
use cosmos_numeric::{
    FieldStorage, IntegerSign, QuadraticRef, RationalRef, RationalSlot, field_integer,
};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn work<const N: usize>(widths: [usize; N], w: usize) -> Vec<u32> {
    vec![0x1234_5678; FieldStorage::<N>::words(widths, w).unwrap()]
}

fn slots<const N: usize, const W: usize>(slots: &mut [[[u32; W]; 2]; N]) -> [RationalSlot<'_>; N] {
    slots.each_mut().map(|[n, d]| RationalSlot {
        numerator: n,
        denominator: d,
    })
}

fn point_slots<const W: usize>(output: &mut [[[[u32; W]; 2]; 2]; 2]) -> [[RationalSlot<'_>; 2]; 2] {
    output.each_mut().map(slots)
}

fn views<'s, 'o>(point: &'s ExactPoint<'o>) -> [QuadraticRef<'s, 'o, 'o>; 2] {
    let view = |value: &'s ExactCoordinate<'o>| {
        value
            .quadratic_view(&mut [0; 8], &mut [0; 8], &mut [0; 8], TOKEN)
            .unwrap()
    };
    [view(point.x()), view(point.y())]
}

fn int(sign: IntegerSign, n: &'static [u32]) -> RationalRef<'static, 'static> {
    field_integer(sign, n, TOKEN).unwrap()
}

fn create(n: i128, d: i128) -> cosmos_numeric::Rational {
    cosmos_numeric::create_rational_from_i128(n, d).unwrap()
}
