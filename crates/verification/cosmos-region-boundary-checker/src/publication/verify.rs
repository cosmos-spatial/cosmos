use super::{PublishedRegionGeometry, RegionCoordinate, RegionPoint, RegionRational, payload::Payload};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::FragmentIntersectionPoint;
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef};
use cosmos_region_boundary::{RegionBoundaryGeometry, RegionBoundaryNumbering};
use core::mem::discriminant;

/// @brief 用稳定号作为双射，从发布读取入口解码实际冻结字槽并逐项对照已检来源。
/// @pre 源通过编号边界 Checker 且未发生修改。目标完全封存并无可写别名。
/// @post 目标的记录和关联完整对应来源，因而继承其精确数值规范性及拓扑语义。
/// @complexity 时间与记录、关联槽及有效幅值长度之和成正比，控制空间 O(1)。
pub(super) fn verify(
    data: &Payload<'_>,
    source: &RegionBoundaryNumbering<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    require(data.shape.points == source.point_count() && data.shape.edges == source.edge_count()
        && data.shape.walks == source.walk_count() && data.shape.components == source.component_count())?;
    data.verify_directory()?;
    for i in 0..source.point_count() {
        observe(cancel)?;
        point(data.point(i)?, source.point(i).ok_or_else(rejected)?, cancel)?;
    }
    for i in 0..source.edge_count() {
        observe(cancel)?;
        let decoded = data.edge(i)?;
        let expected = source.edge(i).ok_or_else(rejected)?;
        require(decoded.endpoints == expected.endpoints && decoded.walk == expected.walk
            && decoded.successor == expected.successor && decoded.left_component == expected.left_component
            && decoded.right_component == expected.right_component)?;
        geometry(decoded.geometry, expected.geometry, cancel)?;
    }
    for i in 0..source.walk_count() {
        observe(cancel)?;
        let decoded = data.walk(i)?;
        let expected = source.walk(i).ok_or_else(rejected)?;
        require(decoded.edge_count() == expected.edge_count && decoded.left_component == expected.left_component)?;
        for (position, edge) in decoded.edges().enumerate() {
            observe(cancel)?;
            require(Some(edge) == source.walk_edge(i, position))?;
        }
    }
    for i in 0..source.component_count() {
        observe(cancel)?;
        let decoded = data.component(i)?;
        let expected = source.component(i).ok_or_else(rejected)?;
        require(decoded.kind == expected.kind && decoded.member_count() == expected.member_count)?;
        for (position, member) in decoded.members().enumerate() {
            observe(cancel)?;
            require(Some(member) == source.component_member(i, position))?;
        }
    }
    Ok(())
}

/// 核对两个坐标的规范有理部分、根分支和完整根内数，保留已检来源的精确值。
pub(super) fn point(
    decoded: RegionPoint<'_>,
    expected: FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let [x, y] = decoded.0;
    match expected {
        FragmentIntersectionPoint::Input(point) => {
            for (decoded, expected) in [(x, point.x), (y, point.y)] {
                rational(decoded.center(), expected.center(), cancel)?;
                match (decoded.radical(), expected.radicand()) {
                    (None, None) => require(matches!(expected.sign(), IntegerSign::Zero))?,
                    (Some((branch, value)), Some(radicand)) => {
                        let sign = match branch {
                            QuadraticBranch::Negative => IntegerSign::Negative,
                            QuadraticBranch::Positive => IntegerSign::Positive,
                        };
                        require(discriminant(&sign) == discriminant(&expected.sign()))?;
                        rational(value, radicand, cancel)?;
                    }
                    _ => return Err(rejected()),
                }
            }
        }
        FragmentIntersectionPoint::Constructed(point) => {
            let (center, radical) = point.x().components();
            coordinate(x, center, radical, cancel)?;
            let (center, radical) = point.y().components();
            coordinate(y, center, radical, cancel)?;
        }
    }
    Ok(())
}

fn coordinate(
    decoded: RegionCoordinate<'_>,
    center: &RationalRef<'_, '_>,
    radical: Option<(QuadraticBranch, &RationalRef<'_, '_>)>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    rational(decoded.center(), center, cancel)?;
    match (decoded.radical(), radical) {
        (None, None) => Ok(()),
        (Some((decoded_branch, value)), Some((branch, radicand))) if discriminant(&decoded_branch) == discriminant(&branch) =>
            rational(value, radicand, cancel),
        _ => Err(rejected()),
    }
}

pub(super) fn geometry(
    decoded: PublishedRegionGeometry<'_>,
    expected: RegionBoundaryGeometry<'_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    match (decoded, expected) {
        (PublishedRegionGeometry::Segment { a, b, c }, RegionBoundaryGeometry::Segment(line)) => {
            rational(a, line.a, cancel)?;
            rational(b, line.b, cancel)?;
            rational(c, line.c, cancel)
        }
        (PublishedRegionGeometry::Arc { h, k, radius_squared, direction },
            RegionBoundaryGeometry::Arc { circle, direction: expected_direction }) => {
            require(discriminant(&direction) == discriminant(&expected_direction))?;
            rational(h, circle.h, cancel)?;
            rational(k, circle.k, cancel)?;
            rational(radius_squared, circle.radius_squared, cancel)
        }
        _ => Err(rejected()),
    }
}

fn rational(decoded: RegionRational<'_>, expected: &RationalRef<'_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
    require(discriminant(&decoded.sign()) == discriminant(&expected.numerator().sign()))?;
    limbs(decoded.numerator_limbs(), expected.numerator().magnitude().limbs(), cancel)?;
    limbs(decoded.denominator_limbs(), expected.denominator().limbs(), cancel)
}

fn limbs(decoded: &[u32], expected: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(decoded.len() == expected.len())?;
    for (decoded, expected) in decoded.chunks(256).zip(expected.chunks(256)) {
        observe(cancel)?;
        require(decoded == expected)?;
    }
    Ok(())
}
