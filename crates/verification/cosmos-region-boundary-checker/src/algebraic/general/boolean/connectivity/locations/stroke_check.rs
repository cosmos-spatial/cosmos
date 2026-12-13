//! 独立核验两个原始参考点、完整闭材料覆盖与逐边原号。
use super::*;
use crate::algebraic::general::metric::stroke_check::StrokeCheck;
use core::cmp::Ordering::{Less,Equal,Greater};

pub(super) fn bind<T:Row>(points:&[Point],segments:&[T],cancel:CancellationToken<'_>) -> Result<()> {
    require(points.len()==segments.len().checked_mul(2).ok_or_else(capacity_error)?)?;
    for (p,s) in points.chunks_exact(2).zip(segments) {
        observe(cancel)?;
        s.bind(p)?;
    }
    Ok(())
}

/// @pre 真实载体、单调片、端点表和保守闭盒已核验。逐对采用独立于生产投影的解析判据。
/// @post 非侵入的正宽材料的参考点必在同一开分量。逐项核销所有实际命中，原号进入优先。
/// @complexity 逐候选常数次精确判定，追溯按原号二分。控制与核销槽在本次调用内归还。
pub(super) fn check<T:Row>(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, segments:&[T],
    table:Table<'_>, kinds:&[u32], ledger:&ResourceLedger, mut audit:Option<disk_audit::Audit<'_, '_>>,
) -> Result<()> {
    let n = segments.len();
    require(grid.count()==n && kinds.len()==n)?;
    let cancel = g.eval.cancel;
    let mut flags = filled(ledger,n,[false;2],cancel)?;
    let mut test = StrokeCheck::new(ledger,cancel)?;
    grid.visit(true,ledger,cancel,|edge,q,_| {
        if segments[q].diameter()!=0 {
            let cmp = segments[q].check(&mut test,g,f,edge,0)?;
            let [entered,contact] = &mut flags.as_mut_slice()[q];
            match cmp {
                Less => *entered = true,
                Equal => *contact = true,
                Greater => return Ok(()),
            }
            if let Some(rows) = &mut audit {
                rows.record(q,f.pieces.as_slice()[edge].source,cmp==Less)?;
            }
        }
        Ok(())
    })?;
    if let Some(rows) = audit { rows.finish(cancel)?; }
    for (q,&kind) in kinds.iter().enumerate() {
        observe(cancel)?;
        let start = table.get(2*q).ok_or_else(rejected)?;
        let end = table.get(2*q+1).ok_or_else(rejected)?;
        if segments[q].diameter()==0 {
            require(kind==0)?;
            continue;
        }
        let [entered,contact] = flags.as_slice()[q];
        if entered { require(kind==3)?; continue; }
        require(start==end)?;
        require(match end {
            Location::Interior { .. } => if contact { kind==2 } else { kind==1 },
            Location::Complement { .. } => if contact { kind==4 } else { kind==5 },
            Location::Boundary { .. } => false,
        })?;
    }
    Ok(())
}
