//! 线面裁剪的分维选择及按真实经过与端点的独立核对。
use super::*;

pub(super) struct Selected<'l> {
    pub(super) curves:BudgetedScratch<'l,bool>,
    pub(super) points:BudgetedScratch<'l,bool>,
}

/// @pre 两组均为规范边，各组在任一开原子上至多经过一次。只有第一组贡献覆盖。
/// @post 线上原子属于闭材料当且仅当至少一个相邻扇区在内。孤点不与所留曲段重报。
/// @complexity 与实际原子和顶点数线性，临时数据与冻结共用工作账。
pub(super) fn select<'l>(
    a:&Arrangement<'_>, coverage:&Coverage<'_>, deltas:&[[i64;2]], mode:Mode,
    ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<Selected<'l>> {
    let n = a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    require(deltas.len()==n)?;
    let mut curves = filled(ledger,n,false,cancel)?;
    for (i,slot) in curves.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        if deltas[i][1]==0 { continue; }
        let covered = coverage.scores(2*i)[0]>0 || coverage.scores(2*i+1)[0]>0;
        *slot = covered != (mode==Mode::Difference);
    }
    let mut points = filled(ledger,a.vertices.len(),false,cancel)?;
    if mode==Mode::Ordinary {
        for (v,slot) in points.as_mut_slice().iter_mut().enumerate() {
            observe(cancel)?;
            let (mut wire,mut material,mut selected) = (false,false,false);
            for &h in coverage.ring(v) {
                observe(cancel)?;
                wire |= deltas[h/2][1]!=0;
                material |= coverage.scores(h)[0]>0;
                selected |= curves.as_slice()[h/2];
            }
            *slot = wire && material && !selected;
        }
    }
    Ok(Selected { curves,points })
}

/// @post 从分组切口重建出现，边界共段无需按方向区分。孤点必在两组边界上，
/// 否则线网在材料内部的该点至少邻接一条被覆盖的非零曲段。
/// @complexity 逐实际经过、原子和顶点核对，不遍历候选出边环或重跑生产选择。
pub(super) fn verify(
    a:&Arrangement<'_>, coverage:&Coverage<'_>, deltas:&[[i64;2]], split:usize,
    mode:Mode, result:&Selected<'_>, ledger:&ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<()> {
    const AREA:u8 = 1;
    const WIRE:u8 = 2;
    const SEGMENT:u8 = 4;
    let n = a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    require(deltas.len()==n && result.curves.as_slice().len()==n && result.points.as_slice().len()==a.vertices.len())?;
    let mut roles = filled(ledger,n,0u8,cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let bit = if pass.fragment<split { AREA } else { WIRE };
        let slot = &mut roles.as_mut_slice()[pass.atom];
        require(*slot & bit==0)?;
        *slot |= bit;
    }
    let mut vertices = filled(ledger,a.vertices.len(),0u8,cancel)?;
    for (i,atom) in a.atoms.as_slice().iter().enumerate() {
        observe(cancel)?;
        let mask = roles.as_slice()[i];
        let [region,wire] = deltas[i];
        require(mask!=0 && region.unsigned_abs()==u64::from(mask&AREA!=0)
            && wire.unsigned_abs()==u64::from(mask&WIRE!=0))?;
        let left = coverage.scores(2*i)[0];
        let right = coverage.scores(2*i+1)[0];
        require((mask&AREA!=0)==(left!=right))?;
        let keep = mask&WIRE!=0 && match mode {
            Mode::Difference => mask&AREA==0 && left==0,
            Mode::Ordinary | Mode::Intersection => mask&AREA!=0 || right==1,
        };
        require(keep==result.curves.as_slice()[i])?;
        for v in atom.ends {
            vertices.as_mut_slice()[v] |= if keep { mask | SEGMENT } else { mask };
        }
    }
    for (&flag,&actual) in vertices.as_slice().iter().zip(result.points.as_slice()) {
        observe(cancel)?;
        require(actual==(mode==Mode::Ordinary && flag==(AREA|WIRE)))?;
    }
    Ok(())
}
