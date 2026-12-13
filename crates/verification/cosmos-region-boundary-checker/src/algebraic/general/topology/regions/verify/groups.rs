use super::*;

/// @pre 环序检查已核对每个周期的唯一完整遍历。图中没有额外孤立点。
/// @post 每组是真实连通骨架，原子表无遗漏或重复，盒和最低点从实际顶点核对。
/// @complexity 时间及暂存均与顶点、原子数成线性，精确比较另计。
pub(super) fn lowest<'l>(
    g:&mut Geometry<'_, '_>, a:&Arrangement<'_>, c:&Coverage<'_,2>, s:&Groups<'_>,
    ledger:&'l ResourceLedger,
) -> Result<BudgetedScratch<'l,usize>> {
    let cancel = g.eval.cancel;
    let points = a.vertices.as_slice();
    let atoms = a.atoms.as_slice();
    let groups = s.boxes.len();
    let owners = s.owners.as_slice();
    let offsets = s.offsets.as_slice();
    // 没有原子跨组，故只能误合并。再用各连通平面图的 Euler 等式之和排除合并。
    let lhs = c.rotation.cycle_count.checked_add(points.len()).ok_or_else(capacity_error)?;
    let rhs = groups.checked_mul(2).and_then(|n| n.checked_add(atoms.len())).ok_or_else(capacity_error)?;
    require(lhs==rhs && owners.len()==points.len() && s.ids.as_slice().len()==atoms.len())?;
    require(offsets.len()==groups.checked_add(1).ok_or_else(capacity_error)? &&
        offsets[0]==0 && offsets[groups]==atoms.len())?;
    let mut seen = filled(ledger,atoms.len(),false,cancel)?;
    for group in 0..groups {
        observe(cancel)?;
        let range = offsets[group]..offsets[group+1];
        require(!range.is_empty())?;
        for &edge in s.ids.as_slice().get(range).ok_or_else(rejected)? {
            observe(cancel)?;
            let atom = atoms.get(edge).ok_or_else(rejected)?;
            require(!seen.as_slice()[edge] && atom.ends.iter().all(|&v| owners[v]==group))?;
            seen.as_mut_slice()[edge] = true;
        }
    }
    drop(seen);
    let mut low = filled(ledger,groups,usize::MAX,cancel)?;
    let mut flags = filled(ledger,groups,0usize,cancel)?;
    for (i,&p) in points.iter().enumerate() {
        observe(cancel)?;
        let group = owners[i];
        let [lo,hi] = *s.boxes.as_slice().get(group).ok_or_else(rejected)?;
        for axis in 0..2 {
            let l = g.cmp(p[axis],lo[axis])?;
            let h = g.cmp(p[axis],hi[axis])?;
            require(l!=Ordering::Less && h!=Ordering::Greater)?;
            if l==Ordering::Equal { flags.as_mut_slice()[group] |= 1<<axis; }
            if h==Ordering::Equal { flags.as_mut_slice()[group] |= 4<<axis; }
            if axis==1 && l==Ordering::Equal { low.as_mut_slice()[group] = i; }
        }
    }
    for &mask in flags.as_slice() {
        observe(cancel)?;
        require(mask==15)?;
    }
    Ok(low)
}
