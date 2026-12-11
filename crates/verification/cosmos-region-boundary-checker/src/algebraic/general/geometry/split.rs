use super::{Carrier, Geometry, Point};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, try_sort};
use core::cmp::Ordering;

impl Geometry<'_, '_> {
    /// @brief 把真实圆弧按圆的东、北、西、南极点切分。始终返回实际 CCW 次序。
    /// @post 每份在某一闭象限内，两个坐标于开片段内部严格单调。
    /// 不进入所选弧的极点不产生片段，重复极点精确去重。
    pub(in crate::algebraic::general) fn split_arc(
        &mut self, carrier: Carrier, mut endpoints: [Point; 2], direction: ArcDirection,
    ) -> Result<([Point; 6], usize)> {
        let Carrier::Circle { center, radius, .. } = carrier else { return Err(rejected()); };
        if matches!(direction, ArcDirection::Clockwise) { endpoints.swap(0, 1); }
        let [start, end] = endpoints;
        let wraps = self.angle(center, start, end)? == Ordering::Greater;
        let mut result = [start; 6];
        let mut count = 1;
        for point in self.cardinal(center, radius)? {
            let after = self.angle(center, start, point)? == Ordering::Less;
            let before = self.angle(center, point, end)? == Ordering::Less;
            let unique = self.angle(center, start, point)? != Ordering::Equal
                && self.angle(center, point, end)? != Ordering::Equal;
            if unique && if wraps { after || before } else { after && before } {
                result[count] = point;
                count += 1;
            }
        }
        try_sort(&mut result[1..count], |&a, &b| {
            let a_early = self.angle(center, a, start)? == Ordering::Greater;
            let b_early = self.angle(center, b, start)? == Ordering::Greater;
            if a_early == b_early {
                self.angle(center, a, b)
            } else {
                Ok(b_early.cmp(&a_early))
            }
        })?;
        result[count] = end;
        Ok((result, count + 1))
    }
}
