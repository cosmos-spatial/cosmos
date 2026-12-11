use super::symbol::{self, Terms};
use crate::algebraic::general::{events::{Atom, reverse}, geometry::{Carrier, Geometry, Point}};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, algebraic_pair::AlgebraicCoordinateFormula};
use cosmos_numeric::RadicalWorkspace;
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Germ {
    carrier: Carrier,
    positive: bool,
    direction: Option<ArcDirection>,
}

impl Germ {
    pub(super) fn new(atom: Atom, carrier: Carrier, reverse_direction: bool) -> Self {
        let direction = if reverse_direction { atom.arc.map(reverse) } else { atom.arc };
        Self { carrier, positive: !reverse_direction, direction }
    }

    pub(super) fn half(self, g: &mut Geometry<'_, '_>, point: Point) -> Result<bool> {
        let [x,y] = point;
        let [a,b,_] = self.carrier.coefficients();
        g.eval.run([g.numbers.get(x)?,g.numbers.get(y)?,g.numbers.get(a)?,g.numbers.get(b)?], 48,
            |w,_,[x,y,a,b]| {
                let v = self.tangent(w,[x,y],[a.numerator.constant,b.numerator.constant])?;
                half(w,v,x.numerator.radicand)
            })
    }

    /// @brief 比较共点半边向外真实切向的环序，同切线时按有向曲率分开。
    /// @pre 点的两轴共用正分母和被选判别式。每载体至多一源根。
    /// @post 两个不同半边若有序相等，说明其开支撑仍重合，应拒绝该嵌入。
    pub(super) fn cmp(self, other: Self, g: &mut Geometry<'_, '_>, point: Point) -> Result<Ordering> {
        let [x,y] = point;
        let [a,b,r] = self.carrier.coefficients();
        let [c,d,s] = other.carrier.coefficients();
        let order = g.eval.run(
            [g.numbers.get(x)?,g.numbers.get(y)?,g.numbers.get(a)?,g.numbers.get(b)?,g.numbers.get(c)?,g.numbers.get(d)?],
            110, |w,_,[x,y,a,b,c,d]| {
                let u = self.tangent(w,[x,y],[a.numerator.constant,b.numerator.constant])?;
                let v = other.tangent(w,[x,y],[c.numerator.constant,d.numerator.constant])?;
                let delta = x.numerator.radicand;
                let first = half(w,u,delta)?;
                let second = half(w,v,delta)?;
                if first != second { return Ok(first.cmp(&second)); }
                let lhs = symbol::product(w,u[0],v[1],delta)?;
                let rhs = symbol::product(w,u[1],v[0],delta)?;
                let cross = symbol::sub(w,lhs,rhs)?;
                Ok(symbol::sign(w,cross,delta)?.reverse())
            })?;
        if order != Ordering::Equal { return Ok(order); }
        let first = curvature(self.direction);
        let second = curvature(other.direction);
        Ok(if first != second || first == 0 {
            first.cmp(&second)
        } else {
            let cmp = g.cmp(r,s)?;
            if first < 0 { cmp } else { cmp.reverse() }
        })
    }

    fn tangent(
        self, w: &mut RadicalWorkspace<'_, '_, '_>, [x,y]: [AlgebraicCoordinateFormula; 2], [a,b]: [usize; 2],
    ) -> Result<[Terms; 2]> {
        match (self.carrier,self.direction) {
            (Carrier::Circle { .. },Some(arc)) => {
                let right = symbol::difference(w,x,a)?;
                let up = symbol::difference(w,y,b)?;
                if matches!(arc, ArcDirection::Counterclockwise) {
                    Ok([symbol::negative(w,up)?,right])
                } else {
                    Ok([up,symbol::negative(w,right)?])
                }
            }
            (Carrier::Line(_),None) => {
                let zero = w.integer(0)?;
                let b_sign = w.sign(b)?;
                let preferred = if b_sign == Ordering::Equal { w.sign(a)? } else { b_sign.reverse() };
                if self.positive == (preferred == Ordering::Greater) {
                    Ok([[w.sub(zero,b)?,zero],[a,zero]])
                } else {
                    Ok([[b,zero],[w.sub(zero,a)?,zero]])
                }
            }
            _ => Err(rejected()),
        }
    }
}

fn half(w: &mut RadicalWorkspace<'_, '_, '_>, [x,y]: [Terms; 2], delta: usize) -> Result<bool> {
    let y = symbol::sign(w,y,delta)?;
    Ok(y == Ordering::Less || (y == Ordering::Equal && symbol::sign(w,x,delta)? == Ordering::Less))
}

fn curvature(arc: Option<ArcDirection>) -> i8 {
    match arc {
        Some(ArcDirection::Clockwise) => -1,
        Some(ArcDirection::Counterclockwise) => 1,
        None => 0,
    }
}
