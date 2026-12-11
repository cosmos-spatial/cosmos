use crate::algebraic::AlgebraicCoordinate;
use crate::algebraic::general::{geometry::Geometry,numbers::Value};
use crate::error::{observe,rejected,require};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{IntegerSign,QuadraticBranch,RadicalExpression,RadicalWorkspace,field_integer};
use core::cmp::Ordering;

/// @brief 对旧域原值的有理部与正、负实根分支作反向等值检查。
/// @post 可换底域，但实际真值与原只读记录完全相同。
pub(super) fn legacy(
    g:&mut Geometry<'_, '_>,value:Value,center:RationalInputLimbs<'_>,
    radical:Option<(QuadraticBranch,RationalInputLimbs<'_>)>,
) -> Result<()> {
    let value=g.numbers.get(value)?;
    value.check_base()?;
    if radical.is_none() && value.root_count()==0 {
        // 旧源是规范的有理记录。常见有理边、点直接逐段比较幅值。
        let actual=value.coefficient(0,0)?;
        require(core::mem::discriminant(&actual.sign)==core::mem::discriminant(&center.sign))?;
        for (actual,source) in [(actual.numerator,center.numerator),(actual.denominator,center.denominator)] {
            require(actual.len()==source.len())?;
            for (a,b) in actual.chunks(256).zip(source.chunks(256)) {
                observe(g.eval.cancel)?;
                require(a==b)?;
            }
        }
        return Ok(());
    }
    let center=g.eval.rational(center)?;
    let radical=radical.map(|(branch,root)|Ok((branch,g.eval.rational(root)?))).transpose()?;
    g.eval.run([value],36,|w,_,[value]| {
        let center=w.row(&[(0,&center)])?;
        let delta=w.sub(value.numerator.constant,center)?;
        let Some((branch,root))=&radical else {return require(w.sign(delta)?==Ordering::Equal);};
        let radicand=w.row(&[(0,root)])?;
        let weight=w.integer(match branch {QuadraticBranch::Positive=>-1,QuadraticBranch::Negative=>1})?;
        require(w.sign_expression(RadicalExpression {constant:delta,weight,radicand})?==Ordering::Equal)
    })
}

/// @brief 检查真实紧凑公式，乘回原严格正分母并保留各根系数的符号。
/// @pre 候选导入是 D=1 的底域表达式。源紧凑值来自已发布边界的实际字段。
/// @post 两种紧凑表达式均按实等值检查，无需按生产数值的根选取或化简方式复刻。
pub(super) fn compact(g:&mut Geometry<'_, '_>,value:Value,source:AlgebraicCoordinate)->Result<()> {
    let cancel=g.eval.cancel;
    let value=g.numbers.get(value)?;
    value.check_base()?;
    if let Some((center,weight,radicand))=source.radical_quotient() {
        require(radicand>0)?;
        g.eval.run([value],32,|w,_,[value]| {
            let center=integer(w,i128::from(center),cancel)?;
            let left=w.sub(value.numerator.constant,center)?;
            // (v−c)*√d = n。先定分支，再比较 d(v−c)² 与 n²。
            require(w.sign(left)?==weight.cmp(&0))?;
            if weight==0 {return Ok(());}
            let d=integer(w,i128::from(radicand),cancel)?;
            let n=integer(w,weight,cancel)?;
            let left=w.mul(left,left)?;
            let left=w.mul(left,d)?;
            let right=w.mul(n,n)?;
            let difference=w.sub(left,right)?;
            require(w.sign(difference)?==Ordering::Equal)
        })
    } else {
        let (center,[a,b],[d,e],denominator)=source.radical_sum().ok_or_else(rejected)?;
        require(denominator>0)?;
        g.eval.run([value],48,|w,_,[value]| {
            let q=integer(w,i128::from(denominator),cancel)?;
            let left=w.mul(q,value.numerator.constant)?;
            let c=integer(w,center,cancel)?;
            let constant=w.sub(left,c)?;
            let weight=integer(w,-i128::from(a),cancel)?;
            let radicand=integer(w,i128::from(d),cancel)?;
            let other_weight=integer(w,-i128::from(b),cancel)?;
            let other_radicand=integer(w,i128::from(e),cancel)?;
            require(w.sign_two_roots(RadicalExpression {constant,weight,radicand},
                other_weight,other_radicand)?==Ordering::Equal)
        })
    }
}

fn integer(w:&mut RadicalWorkspace<'_, '_, '_>,value:i128,cancel:CancellationToken<'_>)->Result<usize> {
    if let Ok(value)=i32::try_from(value) {return w.integer(value);}
    let magnitude=value.unsigned_abs();
    let words:[u32;4]=core::array::from_fn(|i|(magnitude>>(32*i)) as u32);
    let length=words.iter().rposition(|&word|word!=0).ok_or_else(rejected)?+1;
    let sign=if value<0 {IntegerSign::Negative}else{IntegerSign::Positive};
    let value=field_integer(sign,&words[..length],cancel)?;
    w.row(&[(0,&value)])
}
