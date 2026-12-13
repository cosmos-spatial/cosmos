//! 发生在同一单调片内的切口按坐标序给出。只在片内恢复行进方向。
use super::*;

fn small(n: usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }

/// @pre 来源块顺序和真实经过已核对。每个开原子每侧最多一次经过。
/// @post 所有线原子各占一行，几何编号按入选原子顺序，与线边目录分开。
pub(super) fn draft<'l, const N: usize>(
    m: &Mixed<'_, N>, area: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(BudgetedScratch<'l, bool>, Buffer<'l, u32>)> {
    let n = m.a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    let mut selected = filled(ledger, n, false, cancel)?;
    // 每行暂存几何秩和可能的材料边号。缺失的共边不占用合法编号。
    let mut index = filled(ledger, n, [usize::MAX; 2], cancel)?;
    let mut count = 0usize;
    for (i, &[_, line]) in m.deltas.as_slice().iter().enumerate() {
        observe(cancel)?;
        if line == 0 { continue; }
        selected.as_mut_slice()[i] = true;
        index.as_mut_slice()[i][0] = count;
        count = count.checked_add(1).ok_or_else(capacity_error)?;
    }
    let mut vertices = filled(ledger, m.a.vertices.len(), Location::Exterior, cancel)?;
    for (v, class) in vertices.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        let mut mask = 0;
        for &h in m.coverage.ring(v) {
            observe(cancel)?;
            mask |= if m.coverage.scores(h)[0] > 0 { 1 } else { 2 };
        }
        *class = match mask {
            1 => Location::Interior, 2 => Location::Exterior, 3 => Location::Boundary,
            _ => return Err(rejected()),
        };
    }
    let records = m.a.occurrences.as_slice();
    let pieces = m.f.pieces.as_slice();
    let mut pos = 0;
    while let Some(pass) = records.get(pos).filter(|p| p.fragment < m.split) {
        observe(cancel)?;
        index.as_mut_slice()[pass.atom][1] = pieces[pass.fragment].source;
        pos += 1;
    }
    let blocks = m.f.blocks.as_slice().get(area..).ok_or_else(rejected)?;
    let head = blocks.len().checked_add(1).ok_or_else(capacity_error)?;
    let size = count.checked_mul(4).and_then(|n| n.checked_add(head)).ok_or_else(capacity_error)?;
    let mut words = Buffer::new(ledger, size)?;
    for _ in 0..head { words.push(0, cancel)?; }
    for (edge, block) in blocks.iter().enumerate() {
        observe(cancel)?;
        let [start, stop] = block.range;
        for fragment in start..stop {
            let first = pos;
            while records.get(pos).is_some_and(|pass| pass.fragment == fragment) {
                observe(cancel)?;
                pos += 1;
            }
            require(pos > first)?;
            let forward = m.deltas.as_slice()[records[first].atom][1] > 0;
            for k in 0..pos-first {
                observe(cancel)?;
                let pass = records[if forward { first + k } else { pos - 1 - k }];
                let i = pass.atom;
                let [slot, boundary] = index.as_slice()[i];
                let [material, wire] = m.deltas.as_slice()[i];
                let class = if material != 0 {
                    Location::Boundary
                } else if m.coverage.scores(2 * i)[0] > 0 {
                    Location::Interior
                } else {
                    Location::Exterior
                };
                let mut ends = m.a.atoms.as_slice()[i].ends;
                if !forward { ends.swap(0, 1); }
                let [a, b] = ends.map(|v| vertices.as_slice()[v] as u32);
                let along = material != 0 && material == wire;
                let flags = class as u32 | (a << 2) | (b << 4) | (u32::from(along) << 6);
                let piece = if material == 0 { 0 } else { small(boundary)? };
                words.extend(&[small(slot)?, small(edge)?, flags, piece], cancel)?;
            }
        }
        let end = small((words.len() - head) / 4)?;
        words.as_mut_slice()[edge + 1] = end;
    }
    require(pos == records.len() && words.len() == size)?;
    Ok((selected, words))
}
