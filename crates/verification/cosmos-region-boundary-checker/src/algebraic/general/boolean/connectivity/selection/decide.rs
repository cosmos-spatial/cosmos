use super::*;

/// @pre 输入为当前目录的原材料，已核原子只有一次真实经过。列表已经检查边界。
/// @post 左右成员位相同时去掉跳变，取孔时反转。第二列始终是空材料。
/// @complexity 原始掩码与跳变表分别按分量、原子线性计量。另计环序及绝对锚核验。
pub(super) fn coverage<'l>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>,
    index:&PublishedRegionConnectivity<'_>, pick:Pick<'_>, ledger:&'l ResourceLedger,
) -> Result<Coverage<'l,2>> {
    let cancel = g.eval.cancel;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let n = match pick {
        Pick::Interiors(_) => index.interior_count(),
        Pick::Closed(_) => index.closed_count(),
        Pick::Holes(_) | Pick::FillHoles(_) => index.hole_count().checked_add(1).ok_or_else(capacity_error)?,
        Pick::FillAllHoles => 0,
    };
    let mut mask = filled(ledger,n,false,cancel).map_err(construct)?;
    for &id in pick.ids() {
        observe(cancel).map_err(construct)?;
        mask.as_mut_slice()[id] = true;
    }
    let mut jump = filled(ledger,a.atoms.len(),0i64,cancel).map_err(construct)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel).map_err(construct)?;
        let row = index.piece(f.pieces.as_slice()[pass.fragment].source).ok_or_else(rejected)?;
        let take = mask.as_slice();
        let d = a.atoms.as_slice()[pass.atom].delta;
        require(matches!(d,-1|1))?;
        jump.as_mut_slice()[pass.atom] = match pick {
            Pick::Interiors(_) if take[row.interior] => d,
            Pick::Closed(_) if take[row.closed] => d,
            Pick::Holes(_) if take[row.complement] => -d,
            Pick::FillHoles(_) if !take[row.complement] => d,
            Pick::FillAllHoles if row.complement==0 => d,
            _ => 0,
        };
    }
    drop(mask);
    let delta = |i:usize| [jump.as_slice()[i],0];
    let result = Coverage::build_with(g,f,a,ledger,0b1010,delta).map_err(construct)?;
    result.verify_with(g,a,f,ledger,|[inside,_]| inside,[1,0],delta).map_err(validate)?;
    Ok(result)
}
