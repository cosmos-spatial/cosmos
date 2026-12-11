use super::{bound_source::BoundSource, bounds::Geometry};
use crate::{
    ArcDirection, PointInput, RationalCircleInput, overlap_preflight::invalid,
    segment_order::circular,
};
use cosmos_foundation::Result;
use cosmos_numeric::QuadraticRef;
use core::cmp::Ordering;

/// 在端点盒上补入方向闭区间实际包含的四个轴向极值。
/// 轴和开象限按逆时针交替编号。同一开象限的两个端点仍用精确圆周序区分短区间
/// 与绕过其余整周的长区间。端点在轴上时按闭区间保留该极值。
/// H/E 的既有比较容量足够，`h±√ρ` 和 `k±√ρ` 只借原载体分量。
/// 固定次数精确比较，O(L³) 时间和 O(L) 位独占工作；L=max(H,E)。
pub(super) fn extend<'a, 'n, 'd>(
    axes: &mut [[BoundSource; 2]; 2],
    endpoints: [PointInput<'a, 'n, 'd>; 2],
    circle: RationalCircleInput<'a, 'n, 'd>,
    direction: ArcDirection,
    geometry: &mut Geometry<'_, '_>,
) -> Result<()> {
    let [start, end] = match direction {
        ArcDirection::Counterclockwise => endpoints,
        ArcDirection::Clockwise => [endpoints[1], endpoints[0]],
    };
    let first = sector(start, circle, geometry)?;
    let last = sector(end, circle, geometry)?;
    let wraps = first > last
        || (first == last
            && circular(
                start,
                end,
                circle.h,
                circle.k,
                geometry.workspace,
                geometry.capacity,
                geometry.cancel,
            )? == Ordering::Greater);

    for (sector, axis, side) in [(0, 0, 1), (2, 1, 1), (4, 0, 0), (6, 1, 0)] {
        let after_start = sector >= first;
        let before_end = sector <= last;
        let contained = if wraps {
            after_start || before_end
        } else {
            after_start && before_end
        };
        if contained {
            axes[axis][side] = BoundSource::AxisExtremum;
        }
    }
    Ok(())
}

fn sector(
    point: PointInput<'_, '_, '_>,
    circle: RationalCircleInput<'_, '_, '_>,
    geometry: &mut Geometry<'_, '_>,
) -> Result<u8> {
    use Ordering::{Equal, Greater, Less};
    let x = geometry.compare(point.x.into(), (&QuadraticRef::rational(circle.h)).into())?;
    let y = geometry.compare(point.y.into(), (&QuadraticRef::rational(circle.k)).into())?;
    match (x, y) {
        (Greater, Equal) => Ok(0),
        (Greater, Greater) => Ok(1),
        (Equal, Greater) => Ok(2),
        (Less, Greater) => Ok(3),
        (Less, Equal) => Ok(4),
        (Less, Less) => Ok(5),
        (Equal, Less) => Ok(6),
        (Greater, Less) => Ok(7),
        (Equal, Equal) => Err(invalid()),
    }
}
