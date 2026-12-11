use super::{PublishedNearestPoints, total};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) enum Witness { Separated, CommonRight, CommonLeftShifted }

/// 记源最近对为 p,q，源距离 D。三角不等式给出 max(D−r−t,0) 下界；
/// 从 p、q 沿连线分别移动半径取得该下界。相交时取两闭圆盘在这条线上的共同点。
pub(super) fn choose(
    original: &PublishedNearestPoints, radii: [u32; 2], borrowed: u64, fixed: u64, cancel: CancellationToken<'_>,
) -> Result<Witness> {
    let sum = total(radii);
    let distance = original.distance_nm();
    if distance.compare_shifted(0, sum, cancel, borrowed, fixed)? == Ordering::Greater {
        return Ok(Witness::Separated);
    }
    let left = u64::from(radii[0]);
    if left == sum || (left != 0 && distance.compare_shifted(0, left, cancel, borrowed, fixed)? != Ordering::Greater) {
        Ok(Witness::CommonRight)
    } else {
        Ok(Witness::CommonLeftShifted)
    }
}
