//! 每条真实有向边和整条直线的全部交点候选。闭弧之外的载圆根只用于下游核根。
use super::{Mark, Receiver};
use crate::line_frame::{Arithmetic, Frame, Piece, offset, parameter};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;

/// @brief 逐片生成根及正法向邻支的穿越奇偶。
/// @pre 两端不同，帧和真边来自同一已准入的精确算术区。弧用已有闭弧角序判据。
/// @post 共线段按原始端序，载圆按真值递增。每片至多两次追加，不移交发布权。
/// @complexity 每片常数次精确运算，另计实际根式消元和存储费用。
/// @thread_safety 所有活动值和同步接受端限本次调用，失败不再继续。
pub fn roots<K: Arithmetic>(
    w: &mut K, f: Frame<K::V>, edge: Piece<K::V>, out: &mut impl Receiver<K>,
) -> Result<()> {
    match edge.arc {
        None => straight(w,f,edge,out),
        Some(direction) => circle(w,f,edge,direction,out),
    }
}

fn height<K: Arithmetic>(w: &mut K, f: Frame<K::V>, p: [K::V;2]) -> Result<Ordering> {
    let [x,y] = offset(w,f,p)?;
    let [a,b] = [w.mul(f.d[0],y)?, w.mul(f.d[1],x)?];
    w.compare(a,b)
}

fn point<K: Arithmetic>(w: &mut K, f: Frame<K::V>, t: K::V) -> Result<[K::V;2]> {
    let [x,y] = [w.mul(t,f.d[0])?,w.mul(t,f.d[1])?];
    Ok([w.add(x,f.origin[0])?,w.add(y,f.origin[1])?])
}

// 异侧或仅一端在轴上时，载直线与截线唯一相交。正侧只有一支时奇偶翻转。
fn straight<K: Arithmetic>(
    w: &mut K, f: Frame<K::V>, edge: Piece<K::V>, out: &mut impl Receiver<K>,
) -> Result<()> {
    let [a,b] = edge.ends;
    let sides = [height(w,f,a)?,height(w,f,b)?];
    if sides[0] == sides[1] {
        if sides[0] == Equal {
            for p in [a,b] {
                let delta = offset(w,f,p)?;
                let t = parameter(w,f.d,delta,f.norm)?;
                out.record(w,t,Mark::Along)?;
            }
        }
        return Ok(());
    }
    let [u,v,c] = edge.coefficients;
    let [x,y] = [w.mul(u,f.origin[0])?,w.mul(v,f.origin[1])?];
    let [dx,dy] = [w.mul(u,f.d[0])?,w.mul(v,f.d[1])?];
    let cx = w.sub(c,x)?;
    let numerator = w.sub(cx,y)?;
    let denominator = w.add(dx,dy)?;
    let t = w.div(numerator,denominator)?;
    out.record(w,t,if sides.contains(&Greater) { Mark::Cross } else { Mark::Contact })
}

// 足点参数为 h，两支到 h 的距离平方为 (R²−|F−C|²)/|d|²。
fn circle<K: Arithmetic>(
    w: &mut K, f: Frame<K::V>, edge: Piece<K::V>, direction: ArcDirection,
    out: &mut impl Receiver<K>,
) -> Result<()> {
    let [x,y,radius2] = edge.coefficients;
    let delta = offset(w,f,[x,y])?;
    let h = parameter(w,f.d,delta,f.norm)?;
    let [a,b] = point(w,f,h)?;
    let [u,v] = [w.sub(a,x)?,w.sub(b,y)?];
    let [xx,yy] = [w.mul(u,u)?,w.mul(v,v)?];
    let distance2 = w.add(xx,yy)?;
    let spare = w.sub(radius2,distance2)?;
    match w.sign(spare)? {
        Less => Ok(()),
        Equal => arc_root(w,f,edge,direction,h,Equal,out),
        Greater => {
            let square = w.div(spare,f.norm)?;
            let shift = w.sqrt(square)?;
            let low = w.sub(h,shift)?;
            let high = w.add(h,shift)?;
            arc_root(w,f,edge,direction,low,Less,out)?;
            arc_root(w,f,edge,direction,high,Greater,out)
        }
    }
}

fn arc_root<K: Arithmetic>(
    w: &mut K, f: Frame<K::V>, edge: Piece<K::V>, direction: ArcDirection, t: K::V, branch: Ordering,
    out: &mut impl Receiver<K>,
) -> Result<()> {
    let p = point(w,f,t)?;
    if !out.on_arc(w,p)? { return out.record(w,t,Mark::Outside); }
    let [a,b] = edge.ends;
    let start = w.compare(a[0],p[0])? == Equal && w.compare(a[1],p[1])? == Equal;
    let end = w.compare(b[0],p[0])? == Equal && w.compare(b[1],p[1])? == Equal;
    // 逆时针切矢的法向分量为 d·(P−C)，终点读取反向邻支。
    // 相切时一阶项为零，内点偶穿，端点按圆心所在侧计数。
    let crosses = if !start && !end {
        branch != Equal
    } else if branch == Equal {
        let [x,y,_] = edge.coefficients;
        height(w,f,[x,y])? == Greater
    } else {
        let forward = matches!(direction,ArcDirection::Counterclockwise);
        (branch == Greater) == (forward == start)
    };
    out.record(w,t,if crosses {Mark::Cross} else {Mark::Contact})
}
