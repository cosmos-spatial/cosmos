use super::*;

/// @pre 原始块、经过和真实半边成员位已在同次输入上核对。
/// @post 每个左周期有且仅有一个开分量标签。闭号在骨架及每个内部分量上恒定。
/// @complexity 按冻结行、经过与周期线性核对，同账暂存。
pub(super) fn read<'l>(
    f:&Fragments<'_>, a:&Arrangement<'_>, c:&Coverage<'_,2>, s:&Groups<'_>,
    counts:[usize;3], words:&[u32], ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<BudgetedScratch<'l,Option<Label>>> {
    require(words.len()==f.blocks.len().checked_mul(3).ok_or_else(capacity_error)?)?;
    // 先核对首见顺序和精确计数，再使用候选值作索引或长度。
    let mut next = [0usize,1,0];
    for row in words.chunks_exact(3) {
        observe(cancel)?;
        for (k,&word) in row.iter().enumerate() {
            let id = word as usize;
            require(id<=next[k])?;
            if id==next[k] { next[k] = id.checked_add(1).ok_or_else(capacity_error)?; }
        }
    }
    require(counts==[next[0],next[1]-1,next[2]])?;
    let mut labels = filled(ledger,c.rotation.cycle_count,None,cancel)?;
    let mut interior = filled(ledger,counts[0],usize::MAX,cancel)?;
    let mut group = filled(ledger,s.boxes.len(),usize::MAX,cancel)?;
    let mut seen = filled(ledger,a.atoms.len(),false,cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        require(!seen.as_slice()[pass.atom])?;
        seen.as_mut_slice()[pass.atom] = true;
        let source = f.pieces.as_slice()[pass.fragment].source;
        let pos = source.checked_mul(3).ok_or_else(capacity_error)?;
        let row = &words[pos..pos+3];
        let right = row[1] as usize;
        let left = row[0] as usize;
        let closed = row[2] as usize;
        let atom = a.atoms.as_slice()[pass.atom];
        let owner = s.owners.as_slice()[atom.ends[1]];
        for slot in [&mut interior.as_mut_slice()[left],&mut group.as_mut_slice()[owner]] {
            require(*slot==usize::MAX || *slot==closed)?;
            *slot = closed;
        }
        let even = 2*pass.atom;
        require(c.selects(even)!=c.selects(even+1))?;
        for h in [even,even+1] {
            let value = match c.scores(h) {
                [1,0] => (true,left),
                [0,0] => (false,right),
                _ => return Err(rejected()),
            };
            let slot = &mut labels.as_mut_slice()[c.rotation.cycles.as_slice()[h]];
            require(slot.is_none() || *slot==Some(value))?;
            *slot = Some(value);
        }
    }
    require(a.atoms.len()==a.occurrences.len())?;
    Ok(labels)
}
