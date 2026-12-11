#[allow(dead_code)]
mod overlap_support;

#[path = "arc_division/midpoint.rs"]
mod midpoint;
#[path = "arc_division/ratio.rs"]
mod ratio;
#[path = "arc_division/domain.rs"]
mod domain;
#[path = "arc_division/turn_cost.rs"]
mod turn_cost;

use cosmos_foundation::CancellationToken;
use cosmos_intersection::{
    ArcDirection, ExactCoordinate, ExactPoint, PointInput, PrimitiveFragment, QualifiedFragment,
    RationalCircleInput,
};
use cosmos_numeric::{FieldStorage, QuadraticRef, RationalSlot};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn work<const N: usize>(widths: [usize; N], arithmetic: usize) -> Vec<u32> {
    vec![0x12345678; FieldStorage::<N>::words(widths, arithmetic).unwrap()]
}

fn slots<const W: usize>(values: &mut [[[[u32; W]; 2]; 2]; 2]) -> [[RationalSlot<'_>; 2]; 2] {
    values.each_mut().map(|xy| {
        xy.each_mut().map(|[n, d]| RationalSlot {
            numerator: n,
            denominator: d,
        })
    })
}

fn view<'s, 'o>(p: &'s ExactPoint<'o>) -> [QuadraticRef<'s, 'o, 'o>; 2] {
    let view = |c: &'s ExactCoordinate<'o>| {
        c.quadratic_view(&mut [0; 16], &mut [0; 16], &mut [0; 16], TOKEN)
            .unwrap()
    };
    [view(p.x()), view(p.y())]
}

fn with_circle<R>(
    endpoints: [PointInput<'_, '_, '_>; 2],
    direction: ArcDirection,
    [h, k, rho]: [i128; 3],
    operation: impl FnOnce(QualifiedFragment<'_, '_, '_>) -> R,
) -> R {
    let values = [h, k, rho].map(|v| cosmos_numeric::create_rational_from_i128(v, 1).unwrap());
    let [h, k, rho] = values.each_ref().map(|v| v.as_ref(TOKEN).unwrap());
    let circle = RationalCircleInput {
        h: &h,
        k: &k,
        radius_squared: &rho,
    };
    let cap = cosmos_numeric::quadratic_comparison_capacity(32).unwrap();
    let mut words = vec![0; cap.amplitude_layout().capacity()];
    let source = QualifiedFragment::validate(
        PrimitiveFragment::Arc {
            circle,
            endpoints,
            direction,
        },
        &mut words,
        &cap,
        TOKEN,
    )
    .unwrap();
    operation(source)
}
