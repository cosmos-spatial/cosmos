//! 点、闭直段与解析圆弧在非退化有理轴上的真实参数范围。
use crate::line_frame::{Arithmetic, Frame, Piece, offset, parameter};
use core::cmp::Ordering::Greater;
use cosmos_foundation::Result;

fn at<K: Arithmetic>(w: &mut K, frame: Frame<K::V>, p: [K::V;2]) -> Result<K::V> {
    let delta = offset(w,frame,p)?;
    parameter(w,delta,frame.d,frame.norm)
}

/// 单点的像保留为闭单点。帧和点只借用当前算术区，常数次精确运算，失败不返回半行。
pub fn point<K: Arithmetic>(w: &mut K, frame: Frame<K::V>, p: [K::V;2]) -> Result<[K::V;2]> {
    Ok([at(w,frame,p)?;2])
}

/// @brief 取闭边界片沿 d 的参数极值。垂直于 d 的直段允许投影成单点。
/// @pre 方向非零。弧的半径平方严格正，on_arc 按实际闭弧查询载圆上的点。
/// @post 返回递增或相等的两端。任一运算失败时不返回候选。
/// @complexity 每片常数次精确操作，另按幅值、节点和消元计费。
/// @thread_safety 算术区独占。参数只在当前片的有效期内使用。
pub fn curve<K: Arithmetic>(
    w: &mut K, frame: Frame<K::V>, edge: Piece<K::V>,
    mut on_arc: impl FnMut(&mut K,[K::V;2]) -> Result<bool>,
) -> Result<[K::V;2]> {
    let mut pair = [at(w,frame,edge.ends[0])?,at(w,frame,edge.ends[1])?];
    if w.compare(pair[0],pair[1])? == Greater { pair.swap(0,1); }
    if edge.arc.is_some() {
        // 弧内部驻点的径向平行于 d。整圆的两支分别给出最小与最大值，
        // 只有属于原闭弧时才能替换相应端值。
        let [x,y,radius2] = edge.coefficients;
        let square = w.div(radius2,frame.norm)?;
        let k = w.sqrt(square)?;
        let [u,v] = [w.mul(frame.d[0],k)?,w.mul(frame.d[1],k)?];
        let low = [w.sub(x,u)?,w.sub(y,v)?];
        let high = [w.add(x,u)?,w.add(y,v)?];
        if on_arc(w,low)? { pair[0] = at(w,frame,low)?; }
        if on_arc(w,high)? { pair[1] = at(w,frame,high)?; }
    }
    Ok(pair)
}
