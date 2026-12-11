use super::{Carrier,Evaluator,Numbers};
use crate::algebraic::general::{evaluate::base,packing::ExactEdge};
use cosmos_foundation::Result;
use core::cmp::Ordering;

pub(super) fn rationalize(out:&mut Numbers<'_>,eval:&mut Evaluator<'_, '_>,edge:ExactEdge<'_>) -> Result<Option<Carrier>> {
    let [a,b,c,_] = edge.carry;
    let cancel = eval.cancel;
    eval.run([a,b,c],50,|w,roots,[a,b,c]| {
        let [a,b,c] = [a,b,c].map(|f| f.numerator.constant);
        let zero = w.integer(0)?;
        let one = w.integer(1)?;
        let divisor = if edge.arc.is_some() {one} else if w.sign(a)?==Ordering::Equal {b} else {a};
        let negative_c = if edge.arc.is_none() {w.sub(zero,c)?} else {c};
        let Some(a)=w.rational_quotient(a,divisor)? else {return Ok(None);};
        let Some(b)=w.rational_quotient(b,divisor)? else {return Ok(None);};
        let Some(c)=w.rational_quotient(negative_c,divisor)? else {return Ok(None);};
        let mut values = [super::Value::UNSET;3];
        for (target,row) in values.iter_mut().zip([a,b,c]) {
            *target = out.append(roots,w,base(row,zero,one),cancel)?;
        }
        Ok(Some(Carrier {values,arc:edge.arc}))
    })
}
