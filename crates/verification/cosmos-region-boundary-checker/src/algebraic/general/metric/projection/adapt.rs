//! 把实际源的活动前缀借给逐片运算。公共原语不决定投影极值、穿越或次序。
use super::super::{Arena, Edge, Scalar, feature::{self,Carrier}};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_region_boundary::line_frame::{Arithmetic, Frame, Piece};

impl Arithmetic for Arena<'_, '_> {
    type V = Scalar;
    fn add(&mut self, a: Scalar, b: Scalar) -> Result<Scalar> { a.add(self,b) }
    fn sub(&mut self, a: Scalar, b: Scalar) -> Result<Scalar> { a.sub(self,b) }
    fn mul(&mut self, a: Scalar, b: Scalar) -> Result<Scalar> { a.mul(self,b) }
    fn div(&mut self, a: Scalar, b: Scalar) -> Result<Scalar> { a.div(self,b) }
    fn sqrt(&mut self, a: Scalar) -> Result<Scalar> { a.sqrt(self) }
    fn sign(&mut self, a: Scalar) -> Result<Ordering> { a.sign(self) }
    fn compare(&mut self, a: Scalar, b: Scalar) -> Result<Ordering> { a.compare(self,b) }
}

/// 已准入帧位于各片回退点之前。方向非零，模平方由实际分量精确计算。
pub(super) fn frame(w: &mut Arena<'_, '_>, inputs: [RationalInputLimbs<'_>;4]) -> Result<Frame<Scalar>> {
    let mut take = |i| w.rational(inputs[i]).map(|id| Scalar([id,1]));
    let origin = [take(0)?,take(1)?];
    let d = [take(2)?,take(3)?];
    Ok(Frame { origin,d,norm:feature::norm(w,d)? })
}

pub(super) fn piece(edge: Edge) -> Piece<Scalar> {
    let (coefficients,arc) = match edge.carrier {
        Carrier::Line(abc) => (abc,None),
        Carrier::Circle {center:[x,y],squared_radius,direction} => ([x,y,squared_radius],Some(direction)),
    };
    Piece {ends:edge.ends,coefficients,arc}
}
