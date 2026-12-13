//! 逐条核销冻结目录，不使用生产侧的排序或原子到行号映射。
use super::*;

/// @pre 规范片已独立核对首尾、真实后继、方向和全部入选原子的唯一覆盖。
/// @post 目录中间端点恰对应要冻结的顶点子序列。每行有且仅有全部真实来源。
/// @complexity O(V+E+P) 时间，O(V+E) 同账暂存。
pub(super) fn check(
    a: &Arrangement<'_>, b: &Boundary<'_>, runs: &Runs<'_>, f: &Fragments<'_>,
    sides: Option<boolean::Sides<'_, '_>>, words: &[u32], selected: &[bool], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let (t, by_atom) = boundary_trace::check_header(a,b,runs,words,selected,ledger,cancel,|half, row| {
        if let Some(pair) = sides { pair.check_orientation(half, row)?; }
        Ok(())
    })?;
    if let Some(pair) = sides {
        return pair.check_labels(a,f,by_atom.as_slice(),&t,ledger,cancel);
    }

    // 块已按原始顺序逐个核对，经过按原片排列。对每个真实外露原子，
    // 原号只能递增或重复。逐一消耗目录原号，重复块不需要再次消耗。
    let mut consumed = filled(ledger, t.ends.len(), 0usize, cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let row = by_atom.as_slice()[pass.atom];
        if row == usize::MAX { continue; }
        let actual = t.sources(row).ok_or_else(rejected)?;
        let source = f.pieces.as_slice()[pass.fragment].source;
        let pos = &mut consumed.as_mut_slice()[row];
        if *pos != 0 {
            let previous = actual[*pos-1] as usize;
            if previous == source { continue; }
            require(previous < source)?;
        }
        require(actual.get(*pos).is_some_and(|&s| s as usize == source))?;
        *pos += 1;
    }
    for (i,&n) in consumed.as_slice().iter().enumerate() {
        observe(cancel)?;
        require(n == (t.offsets[i+1]-t.offsets[i]) as usize)?;
    }
    Ok(())
}
