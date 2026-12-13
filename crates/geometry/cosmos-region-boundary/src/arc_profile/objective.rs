//! 圆行程两位置关于参考方向的投影差。半角展开只需两个外根，保留相依根的精确零。

use super::{Exact, Root, exact::{expand, signed}};
use crate::segment_profile::{Square, row};
use core::cmp::Ordering::{self,Equal,Less};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};

// 输入与 F、G 构造至多 44 行，两项判号 8 行，消元至多 16 行，最后判号 4 行。
// 带根权绝对和 < 2^224。四次消元后 3584 位，双操作数预检至多 7170 位。
const ROWS: usize = 80;
const WIDTH: usize = 256;
type Work<'s,'r,'c> = RadicalWorkspace<'s,'r,'c>;

impl Exact<'_, '_> {
    /// 两个图内实根组成的双线性式。单独计量，不改变单图事件的比较字区。
    pub fn objective_words() -> Result<usize> { RadicalWorkspace::words(ROWS,2,WIDTH) }

    /// @brief 判定 a(1−tu)+b(t+u) 的实值符号，含两个相依的图内参数根。
    /// @pre t、u 为已验图内根，系数由 P0 参考方向和原始径向的点积、行列式导出。
    /// @post 各分母均按实值取正。只在两项严格异号时消元，错误和取消原样退出。
    /// @complexity 固定行数、至多两个底根。独占调用方已计量的缓冲，行号不离开判号。
    pub fn bilinear(&mut self, t: Root, u: Root, a: i128, b: i128) -> Result<Ordering> {
        if [a,b].iter().any(|v| v.unsigned_abs() >= 1u128<<64) { return Err(invalid()); }
        let cancel = self.cancel;
        self.evaluate_with(t.form,u.form,ROWS,WIDTH,|w,[i,j]| {
            let z = w.integer(0)?;
            let left = expand(w,t,i,z,cancel)?;
            let right = expand(w,u,j,z,cancel)?;
            let a = row(w,Square::integer(a),0,cancel)?;
            let b = row(w,Square::integer(b),0,cancel)?;
            let (n,d,p,g) = (left.n,left.d,right.n,right.d);
            // t=(n+e√D)/d，u=(p+f√E)/g。交叉乘后的表达式为 F+G√E。
            let (dg,np,ng,pd) = (w.mul(d,g)?,w.mul(n,p)?,w.mul(n,g)?,w.mul(p,d)?);
            let (v,h) = (w.sub(dg,np)?,w.add(ng,pd)?);
            let (av,bh) = (w.mul(a,v)?,w.mul(b,h)?);
            let (bg,ap,bd,an) = (w.mul(b,g)?,w.mul(a,p)?,w.mul(b,d)?,w.mul(a,n)?);
            let (l,r) = (w.sub(bg,ap)?,w.sub(bd,an)?);
            let f = RadicalExpression {
                constant:w.add(av,bh)?, weight:signed(w,l,t.branch,z)?, radicand:left.delta,
            };
            let g = RadicalExpression {
                constant:signed(w,r,u.branch,z)?,
                weight:signed(w,a,-i32::from(t.branch)*i32::from(u.branch),z)?,
                radicand:left.delta,
            };
            sign(w,f,g,right.delta)
        })
    }
}

fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }

/// 在同一个 D 上展开 (v+w√D)²，恰为六行。
fn square(w: &mut Work<'_, '_, '_>, x: RadicalExpression) -> Result<[usize;2]> {
    let aa = w.mul(x.constant,x.constant)?;
    let bb = w.mul(x.weight,x.weight)?;
    let bbd = w.mul(bb,x.radicand)?;
    let ab = w.mul(x.constant,x.weight)?;
    Ok([w.add(aa,bbd)?,w.add(ab,ab)?])
}

/// 判 F+G√E。F 与 G 的行号来自同一张表并共用非负根内式，E 也须非负。
/// 只在严格异号时平方。至多三次单根判号与十六行消元，共占二十八行。
pub(crate) fn sign(
    w: &mut Work<'_, '_, '_>, f: RadicalExpression, g: RadicalExpression, e: usize,
) -> Result<Ordering> {
    if f.radicand != g.radicand { return Err(invalid()); }
    let outer = w.sign(e)?;
    if outer == Less { return Err(invalid()); }
    let left = w.sign_expression(f)?;
    if outer == Equal { return Ok(left); }
    let right = w.sign_expression(g)?;
    if right == Equal || left == right { return Ok(left); }
    if left == Equal { return Ok(right); }
    // 严格异号时，F²−EG² 的符号还须按 F 的正负定向。实值等号无需识别根基关系。
    let [a,b] = square(w,f)?;
    let [c,d] = square(w,g)?;
    let (ec,ed) = (w.mul(e,c)?,w.mul(e,d)?);
    let reduced = RadicalExpression {
        constant:w.sub(a,ec)?, weight:w.sub(b,ed)?, radicand:f.radicand,
    };
    let result = w.sign_expression(reduced)?;
    Ok(if left == Less { result.reverse() } else { result })
}
