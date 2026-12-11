use super::{Packed,controls,evaluate::{Evaluator,base},numbers::{Numbers,Value,ValueRef},packing::ExactEdge,
    topology::borrowed_edge,WORKING_SET_LIMIT};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

/// @brief 用已签发的实际边界，以闭片段关联和半开向右射线判定三态。
/// @note 原孔完全填满时孔心没有边界关联，返回内部。
/// @complexity M 为真实边界片段数，O(M) 次精确判定，幅值暂存随实际最大位长。
pub(in crate::algebraic) fn locate(
    packed:Packed<'_>, point:Point, borrowed:u64, cancel:CancellationToken<'_>, outer:u64,
) -> Result<Ordering> {
    observe(cancel)?;
    let borrowed=borrowed.checked_add(core::mem::size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed = controls()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    let result = locate_core(packed,point,&ledger,cancel);
    ledger.seal()?;
    result
}

fn locate_core(
    packed:Packed<'_>, point:Point, ledger:&ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<Ordering> {
    let mut numbers = Numbers::new(ledger)?;
    let x = numbers.integer(i64::from(point.x()),cancel)?;
    let y = numbers.integer(i64::from(point.y()),cancel)?;
    let p = [numbers.get(x)?,numbers.get(y)?];
    let mut eval = Evaluator::new(ledger,cancel);
    let mut winding = 0i64;
    for i in 0..packed.len() {
        observe(cancel)?;
        let e = packed.edge(i)?;
        let (on,crosses) = visit_edge(&mut eval,e,p,ledger)?;
        if on { return Ok(Ordering::Equal); }
        winding = winding.checked_add(crosses).ok_or_else(capacity_error)?;
    }
    observe(cancel)?;
    require((0..=1).contains(&winding))?;
    Ok(if winding>0 { Ordering::Greater } else { Ordering::Less })
}

fn visit_edge(
    eval:&mut Evaluator<'_, '_>,edge:ExactEdge<'_>,p:[ValueRef<'_>;2],ledger:&ResourceLedger,
) -> Result<(bool,i64)> {
    let [h,k,rho,radius]=edge.carry;
    let circle=edge.arc.is_some();
    let coefficients=[h,k,rho];
    let mut order=edge.calculations;
    if order==0 {return borrowed_edge(eval,circle,coefficients,edge.ends,p);}
    require(circle)?;
    let cancel=eval.cancel;
    let mut scratch=Numbers::new(ledger)?;
    let anchors=eval.run([h,k,radius],26,|w,roots,args| {
        let [h,k,r]=args.map(|n|n.numerator.constant);
        let one=w.integer(1)?;
        let zero=w.integer(0)?;
        let rows=[w.add(h,r)?,w.add(k,r)?,w.sub(h,r)?,w.sub(k,r)?];
        let mut result=[Value::UNSET;4];
        for (value,row) in result.iter_mut().zip(rows) {
            *value=scratch.append(roots,w,base(row,zero,one),cancel)?;
        }
        Ok(result)
    })?;
    let [start,end]=edge.ends;
    let mut first=start;
    let mut crossings=0i64;
    while order!=0 {
        observe(cancel)?;
        let anchor=match order&15 {
            1=>[scratch.get(anchors[0])?,k],
            2=>[h,scratch.get(anchors[1])?],
            3=>[scratch.get(anchors[2])?,k],
            4=>[h,scratch.get(anchors[3])?],
            _=>return Err(rejected()),
        };
        let (on,delta)=borrowed_edge(eval,true,coefficients,[first,anchor],p)?;
        if on {return Ok((true,0));}
        crossings=crossings.checked_add(delta).ok_or_else(capacity_error)?;
        first=anchor;
        order>>=4;
    }
    let (on,delta)=borrowed_edge(eval,true,coefficients,[first,end],p)?;
    Ok((on,crossings.checked_add(delta).ok_or_else(capacity_error)?))
}
