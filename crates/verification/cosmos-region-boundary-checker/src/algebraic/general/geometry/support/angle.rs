use super::{Geometry, Point};
use cosmos_foundation::Result;
use core::cmp::Ordering;

impl Geometry<'_, '_> {
    /// @brief 从正 x 射线逆时针比较两个同圆点。
    /// @pre 两点均在同一正半径圆上，各坐标在当前数值区。
    /// @post 上半圆的横坐标严格递减，下半圆严格递增。每次只比较两个标量，
    /// 即使两点由不同的外层判别式给出也不需要为三点建立全局根基。
    pub(in crate::algebraic::general) fn angle(&mut self, center: Point, p: Point, q: Point) -> Result<Ordering> {
        let mut lower=|p:Point| -> Result<bool> {
            Ok(match self.cmp(p[1],center[1])? {
                Ordering::Less=>true,
                Ordering::Greater=>false,
                Ordering::Equal=>self.cmp(p[0],center[0])?==Ordering::Less,
            })
        };
        let [a,b]=[lower(p)?,lower(q)?];
        if a!=b {return Ok(a.cmp(&b));}
        let x=self.cmp(p[0],q[0])?;
        Ok(if a {x} else {x.reverse()})
    }
}
