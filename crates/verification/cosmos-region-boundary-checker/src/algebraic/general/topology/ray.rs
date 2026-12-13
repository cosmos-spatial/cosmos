use super::symbol::{self, Terms};
use crate::algebraic::general::{
    evaluate::Evaluator,geometry::{Carrier,Geometry,Point},numbers::ValueRef,
};
use crate::error::observe;
use cosmos_foundation::Result;
use core::cmp::Ordering;

/// @brief 以水平向右射线读取此闭单调支撑的关联和半开穿越方向。
/// @pre 线或象限弧的两端点是同一实际原子，查询点由共同判别式和正分母给出。
/// @return 如果命中完整支撑，布尔值为真。无命中时穿越为 −1、0 或 1。
pub(in crate::algebraic::general) fn edge(
    g: &mut Geometry<'_, '_>, carrier: Carrier, endpoints: [Point; 2], p: Point,
) -> Result<(bool,i64)> {
    observe(g.eval.cancel)?;
    if misses(endpoints,p) { return Ok((false,0)); }
    let [[a,b],[c,d]] = endpoints;
    let [u,v,r] = carrier.coefficients();
    let [x,y] = p;
    let get = |value| g.numbers.get(value);
    borrowed_edge(&mut g.eval,matches!(carrier,Carrier::Circle {..}),
        [get(u)?,get(v)?,get(r)?],[[get(a)?,get(b)?],[get(c)?,get(d)?]],[get(x)?,get(y)?])
}

/// @brief 检查器沿原坐标系正 y 方向探测。交换两轴后复用闭单调片关联及半开交汇谓词。
/// @post 交换两轴反向定向，交汇计数取相反数以恢复原坐标系的有向绕数。
pub(in crate::algebraic::general) fn positive_y(
    g: &mut Geometry<'_, '_>, carrier: Carrier, [[a,b],[c,d]]: [Point;2], [x,y]: Point,
) -> Result<(bool,i64)> {
    observe(g.eval.cancel)?;
    if misses([[b,a],[d,c]],[y,x]) { return Ok((false,0)); }
    let [u,v,r] = carrier.coefficients();
    let get = |value| g.numbers.get(value);
    let (on,crossing) = borrowed_edge(&mut g.eval,matches!(carrier,Carrier::Circle {..}),
        [get(v)?,get(u)?,get(r)?],[[get(b)?,get(a)?],[get(d)?,get(c)?]],[get(y)?,get(x)?])?;
    Ok((on,-crossing))
}

/// @brief 用两个单调轴的端点外包判定正 x 闭射线必为空。
/// @pre 输入原子在两轴单调，`Value` 的比较只报告有证的严格分离。
/// @post 严格同侧或整条边处在起点后方才返回真，未知或相接保留原精确裁决。
/// @complexity 常数次定点外包比较，无暂存申请。
fn misses([[a,b],[c,d]]:[Point;2],[x,y]:Point) -> bool {
    let side=y.separates(b);
    side.is_some_and(|order| matches!(order,Ordering::Less|Ordering::Greater) && y.separates(d)==Some(order))
        || (x.separates(a)==Some(Ordering::Greater) && x.separates(c)==Some(Ordering::Greater))
}

pub(in crate::algebraic::general) fn borrowed_edge(
    eval: &mut Evaluator<'_, '_>, circle:bool, [u,v,r]:[ValueRef<'_>;3],
    endpoints:[[ValueRef<'_>;2];2], p:[ValueRef<'_>;2],
) -> Result<(bool,i64)> {
    let [[a,b],[c,d]] = endpoints;
    // 对计算成环绕数的射线，采用含下端和不含上端。先独立核对闭支撑及水平贡献。
    let height = eval.compare_views(b,d)?;
    let (low,high) = if height == Ordering::Greater { (d,b) } else { (b,d) };
    if eval.compare_views(p[1],low)? == Ordering::Less || eval.compare_views(p[1],high)? == Ordering::Greater {
        return Ok((false,0));
    }
    let [x,y] = p;
    let [x_order,implicit] = eval.run(
        [x,y,u,v,r], 74,
        |w,_,[x,y,u,v,r]| {
            let [u,v,r] = [u,v,r].map(|x| x.numerator.constant);
            let delta = x.numerator.radicand;
            let zero = w.integer(0)?;
            match circle {
                false => {
                    let xt = symbol::product(w,[x.numerator.constant,x.numerator.weight],[u,zero],delta)?;
                    let yt = symbol::product(w,[y.numerator.constant,y.numerator.weight],[v,zero],delta)?;
                    let constant = w.mul(x.denominator,r)?;
                    let constant = w.sub(xt[0],constant)?;
                    let sum: Terms = [w.add(constant,yt[0])?,w.add(xt[1],yt[1])?];
                    Ok([w.sign(u)?,symbol::sign(w,sum,delta)?])
                }
                true => {
                    let xrel = symbol::difference(w,x,u)?;
                    let yrel = symbol::difference(w,y,v)?;
                    let x2 = symbol::product(w,xrel,xrel,delta)?;
                    let y2 = symbol::product(w,yrel,yrel,delta)?;
                    let dd = w.mul(x.denominator,x.denominator)?;
                    let rdd = w.mul(r,dd)?;
                    let constant = w.add(x2[0],y2[0])?;
                    let sum = [w.sub(constant,rdd)?,w.add(x2[1],y2[1])?];
                    Ok([symbol::sign(w,xrel,delta)?,symbol::sign(w,sum,delta)?])
                }
            }
        },
    )?;
    let side = match circle {
        false => x_order,
        true => {
            let side = eval.compare_views(a,u)?;
            if side == Ordering::Equal { eval.compare_views(c,u)? } else { side }
        }
    };
    let hit = if implicit != Ordering::Equal {
        false
    } else if circle {
        x_order == Ordering::Equal || x_order == side
    } else {
        let from = eval.compare_views(a,x)?;
        let to = eval.compare_views(c,x)?;
        from != to || from == Ordering::Equal
    };
    if hit { return Ok((true,0)); }
    if height == Ordering::Equal || eval.compare_views(y,high)? == Ordering::Equal { return Ok((false,0)); }
    let to_right = match circle {
        false => x_order != implicit,
        true if side == Ordering::Greater =>
            x_order == Ordering::Less || implicit == Ordering::Less,
        true => x_order == Ordering::Less && implicit == Ordering::Greater,
    };
    Ok((false, if !to_right { 0 } else if height == Ordering::Less { 1 } else { -1 }))
}

#[cfg(test)]
mod tests;
