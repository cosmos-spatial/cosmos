use super::Geometry;
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::{
    ArcDirection, FragmentIntersectionComponent, PointInput, PrimitiveFragment, RationalLineInput,
    fragment_pair_capacity, fragment_pair_intersection,
};
use cosmos_numeric::{IntegerSign, QuadraticRef, RationalRef, integer_from_parts, natural_from_canonical_limbs};

pub(super) struct PairScratch<'w> {
    pub(super) work: &'w mut [u32],
    pub(super) output: &'w mut [u32],
    pub(super) carrier_bits: u64,
    pub(super) endpoint_bits: u64,
}

/// @brief 将给定轴向闭线段与已核的实际子边求普通交集。
/// @pre 两个不同有理端点在同一指定轴向线上，子边借同批已核极值细分。
/// @post 完整遍历点、重叠等全部交分量。二维 Checker 决定是否允许接触。
/// @complexity 固定次线弧精确运算，O(L³) 时间和 O(L) 位幅值。单对结果不逃逸暂存。
pub(super) fn intersections(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    edge: usize,
    axis: usize,
    constant: &RationalRef<'_, '_>,
    [lo, hi]: [&RationalRef<'_, '_>; 2],
    pair: &mut PairScratch<'_>,
    mut found: impl FnMut(
        FragmentIntersectionComponent<'_, '_, '_, '_, '_>,
        &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    ) -> Result<()>,
) -> Result<()> {
    let s = geom.skeleton;
    let half = geom.half(2 * edge)?;
    let p = s.point(half.endpoints[0]).ok_or_else(rejected)?;
    let q = s.point(half.endpoints[1]).ok_or_else(rejected)?;
    let p = geom.numbers.predicates.refined_point_view(&p)?;
    let q = geom.numbers.predicates.refined_point_view(&q)?;
    let endpoints = [p.point(), q.point()];
    let actual = match geom.primitive(half.atom)? {
        PrimitiveFragment::Segment { line, .. } => PrimitiveFragment::Segment { line, endpoints },
        PrimitiveFragment::Arc { circle, .. } => PrimitiveFragment::Arc {
            circle,
            endpoints,
            direction: ArcDirection::Counterclockwise,
        },
    };

    const ONE: &[u32] = &[1];
    let cancel = geom.numbers.cancel;
    let unit = |sign, magnitude| {
        let n = natural_from_canonical_limbs(magnitude, cancel)?;
        let d = natural_from_canonical_limbs(ONE, cancel)?;
        RationalRef::from_unit_denominator(integer_from_parts(sign, n, cancel)?, d, cancel)
    };
    let zero = unit(IntegerSign::Zero, &[])?;
    let one = unit(IntegerSign::Positive, ONE)?;
    let minus = constant.negated(cancel)?;
    let coeff = if axis == 0 {
        [&one, &zero]
    } else {
        [&zero, &one]
    };
    let [v, low, high] = [constant, lo, hi].map(QuadraticRef::rational);
    let endpoints = [&low, &high].map(|w| {
        if axis == 0 {
            PointInput { x: &v, y: w }
        } else {
            PointInput { x: w, y: &v }
        }
    });
    let wall = PrimitiveFragment::Segment {
        line: RationalLineInput {
            a: coeff[0],
            b: coeff[1],
            c: &minus,
        },
        endpoints,
    };
    let cap = fragment_pair_capacity(actual, wall, pair.carrier_bits, pair.endpoint_bits)?;
    let result = fragment_pair_intersection(
        actual,
        wall,
        pair.work,
        pair.output,
        &cap,
        geom.numbers.cancel,
    )?;
    for i in 0..result.len() {
        found(result.get(i).ok_or_else(rejected)?, geom)?;
    }
    Ok(())
}
