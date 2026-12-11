use super::{Carrier,Coordinate,Evaluator,Numbers,Point};
use crate::algebraic::general::{evaluate::base,numbers::ValueRef};
use crate::error::{rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::algebraic_pair::{
    AlgebraicCarrier,AlgebraicCoordinateFormula,AlgebraicPair,AlgebraicPointFormula,
    algebraic_point_cmp,intersect_algebraic_carriers,
};
use cosmos_numeric::{QuadraticBranch,RadicalWorkspace};
use core::cmp::Ordering;

pub(super) fn necessary(
    out:&mut Numbers<'_>,eval:&mut Evaluator<'_, '_>,prev:Carrier,next:Carrier,actual:[ValueRef<'_>;2],
) -> Result<Option<Point>> {
    let cancel = eval.cancel;
    let [a,b,c] = prev.values.map(|value| out.get(value));
    let [d,e,f] = next.values.map(|value| out.get(value));
    let [a,b,c,d,e,f] = [a?,b?,c?,d?,e?,f?];
    // 两组三个规范有理值均由载体规范化建立，先核每个相等值。
    let mut equal = prev.arc.is_some()==next.arc.is_some();
    for (a,b) in [(a,d),(b,e),(c,f)] {
        if eval.compare_views(a,b)?!=Ordering::Equal { equal=false; }
    }
    if equal && next.arc.is_none() { return Ok(None); }
    let [x,y] = actual;
    let vertical = if equal && eval.compare_views(x,d)?==Ordering::Equal {
        Some(true)
    } else if equal && eval.compare_views(y,e)?==Ordering::Equal {
        Some(false)
    } else {
        if equal {return Ok(None);}
        None
    };

    // 使用单独输出来避开数值区的活动借用。退休辅助分点后，所有必要点都
    // 是两条旧域不同载体的交点，或同圆与某轴的极值交点。
    let mut temp = Numbers::new(eval.ledger)?;
    let values = eval.run([a,b,c,d,e,f,x,y],180,|w,roots,[a,b,c,d,e,f,x,y]| {
        let zero = w.integer(0)?;
        let one = w.integer(1)?;
        let first = carrier(w,prev.arc.is_some(),[a,b,c])?;
        let second = match vertical {
            Some(true)=>AlgebraicCarrier::Line([one,zero,d.numerator.constant]),
            Some(false)=>AlgebraicCarrier::Line([zero,one,e.numerator.constant]),
            None=>carrier(w,next.arc.is_some(),[d,e,f])?,
        };
        let actual = AlgebraicPointFormula([x,y]);
        let selected = match intersect_algebraic_carriers(w,first,second)? {
            AlgebraicPair::One(p)=>p,
            AlgebraicPair::Two([p,q])=>{
                if algebraic_point_cmp(w,p,actual)?==Ordering::Equal {p} else {q}
            }
            _=>return Err(rejected()),
        };
        require(algebraic_point_cmp(w,selected,actual)?==Ordering::Equal)?;
        let [x,y]=selected.0;
        let sx = reduced(w,x)?;
        let sy = reduced(w,y)?;
        let mut store = |(center,root): (usize,Option<(QuadraticBranch,usize)>)| -> Result<Coordinate> {
            let center = temp.append(roots,w,base(center,zero,one),cancel)?;
            let radical = root.map(|(branch,r)| Ok((branch,temp.append(roots,w,base(r,zero,one),cancel)?))).transpose()?;
            Ok(Coordinate {center,radical})
        };
        Ok([store(sx)?,store(sy)?])
    })?;
    let shift = out.extend_from(&temp,cancel)?;
    let mut point = values;
    for c in &mut point {
        c.center = c.center.relocated(shift)?;
        c.radical = c.radical.map(|(sign,value)| Ok((sign,value.relocated(shift)?))).transpose()?;
    }
    Ok(Some(point))
}

fn carrier(
    w:&mut RadicalWorkspace<'_, '_,'_>,circle:bool,values:[AlgebraicCoordinateFormula;3],
) -> Result<AlgebraicCarrier> {
    let [a,b,c] = values.map(|v| v.numerator.constant);
    if circle {return Ok(AlgebraicCarrier::Circle([a,b,c]));}
    let zero = w.integer(0)?;
    Ok(AlgebraicCarrier::Line([a,b,w.sub(zero,c)?]))
}

fn reduced(
    w:&mut RadicalWorkspace<'_, '_,'_>, point:AlgebraicCoordinateFormula,
) -> Result<(usize,Option<(QuadraticBranch,usize)>)> {
    let p = point.numerator;
    let center = w.div_rational(p.constant,point.denominator)?;
    let weight = w.div_rational(p.weight,point.denominator)?;
    let sign = w.sign(weight)?;
    if sign==Ordering::Equal || w.sign(p.radicand)?==Ordering::Equal {return Ok((center,None));}
    let square = w.mul(weight,weight)?;
    let radicand = w.mul(square,p.radicand)?;
    if let Some(root)=w.sqrt_rational_row(radicand)? {
        let value = if sign==Ordering::Greater {w.add(center,root)?} else {w.sub(center,root)?};
        return Ok((value,None));
    }
    let branch = if sign==Ordering::Greater {QuadraticBranch::Positive} else {QuadraticBranch::Negative};
    Ok((center,Some((branch,radicand))))
}
