use super::{Carrier, Geometry, Point, Value};
use cosmos_foundation::Result;

impl Geometry<'_, '_> {
    /// @brief 直段的两条平行边、两条端法线与矩形的四个有序连接点。
    /// @pre [a,b,c] 为原有理载线的 ax+by=c，端点相异，r>0。
    /// @post 法向为 (a,b)，四角按 [start+n,end+n,end−n,start−n]。
    pub(in crate::algebraic::general) fn strip(
        &mut self, [a, b, c]: [Value; 3], [[x, y], [u, v]]: [Point; 2], r: Value,
    ) -> Result<([Carrier; 4], [Point; 4])> {
        let [d] = self.eval.construct_base(&mut self.numbers, [a, b], 20, |w, [a,b]| {
            let aa = w.mul(a,a)?;
            let bb = w.mul(b,b)?;
            Ok([w.add(aa,bb)?])
        })?;
        let length = self.sqrt_rational(d)?;
        let [wx, wy, plus, minus] = self.eval.construct_base(
            &mut self.numbers, [a,b,c,d,length,r], 48, |w, [a,b,c,d,length,r]| {
                let shift = w.mul(r,length)?;
                let scale = w.div_rational(shift,d)?;
                Ok([w.mul(a,scale)?, w.mul(b,scale)?, w.add(c,shift)?, w.sub(c,shift)?])
            },
        )?;
        let [apx, apy, amx, amy, negative_b, start] = self.eval.construct_base(
            &mut self.numbers, [a,b,wx,wy,x,y], 48, |w, [a,b,wx,wy,x,y]| {
                let bx = w.mul(b,x)?;
                let ay = w.mul(a,y)?;
                let zero = w.integer(0)?;
                Ok([w.add(x,wx)?, w.add(y,wy)?, w.sub(x,wx)?, w.sub(y,wy)?, w.sub(zero,b)?, w.sub(ay,bx)?])
            },
        )?;
        let [bpx, bpy, bmx, bmy, end] = self.eval.construct_base(
            &mut self.numbers, [a,b,wx,wy,u,v], 48, |w, [a,b,wx,wy,u,v]| {
                let bu = w.mul(b,u)?;
                let av = w.mul(a,v)?;
                Ok([w.add(u,wx)?, w.add(v,wy)?, w.sub(u,wx)?, w.sub(v,wy)?, w.sub(av,bu)?])
            },
        )?;
        Ok((
            [Carrier::Line([a,b,plus]), Carrier::Line([negative_b,a,end]), Carrier::Line([a,b,minus]),
             Carrier::Line([negative_b,a,start])],
            [[apx,apy], [bpx,bpy], [bmx,bmy], [amx,amy]],
        ))
    }

    /// @brief 经过圆心和真实径向端点的直线，载体只引入该端点所属的源根。
    pub(in crate::algebraic::general) fn radial_line(&mut self, [h,k]: Point, [x,y]: Point) -> Result<Carrier> {
        let terms = self.eval.construct_base(&mut self.numbers, [h,k,x,y], 30, |w, [h,k,x,y]| {
            let a = w.sub(y,k)?;
            let b = w.sub(h,x)?;
            let ah = w.mul(a,h)?;
            let bk = w.mul(b,k)?;
            Ok([a,b,w.add(ah,bk)?])
        })?;
        Ok(Carrier::Line(terms))
    }

    /// @brief 弧径向端点按距离沿原径向缩放。缩放因子为 1±r√ρ/ρ。
    pub(in crate::algebraic::general) fn radial_shift(
        &mut self, [h,k]: Point, [x,y]: Point, rho: Value, radius: Value, r: Value, outward: bool,
    ) -> Result<Point> {
        self.eval.construct_base(&mut self.numbers, [h,k,x,y,rho,radius,r], 48, |w, [h,k,x,y,rho,radius,r]| {
            let rr = w.mul(r,radius)?;
            let scale = w.div_rational(rr,rho)?;
            let one = w.integer(1)?;
            let scale = if outward { w.add(one,scale)? } else { w.sub(one,scale)? };
            let u = w.sub(x,h)?;
            let v = w.sub(y,k)?;
            let u = w.mul(u,scale)?;
            let v = w.mul(v,scale)?;
            Ok([w.add(h,u)?, w.add(k,v)?])
        })
    }

    pub(in crate::algebraic::general) fn offset_circle(
        &mut self, center: Point, radius: Value, r: Value, outward: bool,
    ) -> Result<Carrier> {
        let [radius, rho] = self.eval.construct_base(&mut self.numbers, [radius,r], 18, |w, [radius,r]| {
            let radius = if outward { w.add(radius,r)? } else { w.sub(radius,r)? };
            Ok([radius, w.mul(radius,radius)?])
        })?;
        Ok(Carrier::Circle { center, radius, rho })
    }
}
