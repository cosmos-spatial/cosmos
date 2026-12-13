//! 从真实经过校验两侧开面、顶点关联与冻结几何秩。此处不读取生成用的赋权表和排序结果。
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Cursor {
    wire: bool,
    wall: bool,
    offset: usize,
    used: usize,
    prior: Option<usize>,
}

/// @pre 真实来源按原边和单调片连续，普通分段的几何秩已与线原子逐一绑定。
/// @post 每个触线的材料顶点恰占一段载荷。多价顶点只扫描实际材料经过一次。
/// @complexity 按顶点、原子、实际经过和各个不同命中线性检查。
pub(super) fn check(
    m: &Mixed<'_, 2>, index: &Index<'_>, count: usize, words: &[u32],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let atoms = m.a.atoms.as_slice();
    let mut origin = filled(ledger, atoms.len(), None, cancel)?;
    let mut vertices = filled(ledger, m.a.vertices.len(), Cursor::default(), cancel)?;
    for pass in m.a.occurrences.as_slice() {
        observe(cancel)?;
        let i = pass.atom;
        let material = pass.fragment < m.split;
        for v in atoms[i].ends {
            let cursor = &mut vertices.as_mut_slice()[v];
            if material { cursor.wall = true; } else { cursor.wire = true; }
        }
        if !material { continue; }
        let source = m.f.pieces.as_slice()[pass.fragment].source;
        require(origin.as_mut_slice()[i].replace(source).is_none())?;
        let ids = index.piece(source).ok_or_else(rejected)?;
        // 相对于材料原边方向的左右两侧，分别对应连通目录里的开闭号和补集号。
        let sign = m.deltas.as_slice()[i][0];
        require(matches!(sign, -1 | 1))?;
        let left = 2 * i + usize::from(sign < 0);
        let [inside, closed] = m.coverage.scores(left);
        let [outside, complement] = m.coverage.scores(left ^ 1);
        require(inside > 0 && closed > 0 && outside == 0 && complement >= 0)?;
        require((inside - 1) as usize == ids.interior && (closed - 1) as usize == ids.closed)?;
        require(complement as usize == ids.complement)?;
    }
    let head = count.checked_mul(4).ok_or_else(capacity_error)?;
    require(count > 0 && head <= words.len())?;
    check_lists(m, index, words, head, vertices.as_mut_slice(), cancel)?;

    let mut rows = words[..head].chunks_exact(4);
    for (i, atom) in atoms.iter().enumerate() {
        observe(cancel)?;
        let piece = origin.as_slice()[i];
        let left = m.coverage.scores(2 * i);
        if piece.is_none() { require(left == m.coverage.scores(2 * i + 1))?; }
        if m.deltas.as_slice()[i][1] == 0 { continue; }
        let row = rows.next().ok_or_else(rejected)?;
        if let Some(k) = piece {
            let ids = index.piece(k).ok_or_else(rejected)?;
            require(row[0] as usize == ids.closed && row[1] as usize == k)?;
        } else {
            require(left == [i64::from(row[0]), i64::from(row[1])])?;
            require(if row[0] == 0 {
                row[1] as usize <= index.hole_count()
            } else {
                row[1] > 0 && row[1] as usize <= index.closed_count()
            })?;
        }
        let flip = usize::from(matches!(atom.arc, Some(ArcDirection::Clockwise)));
        for end in 0..2 {
            let v = atom.ends[end ^ flip];
            require(row[end + 2] as usize == vertices.as_slice()[v].offset)?;
        }
    }
    require(rows.next().is_none())
}

fn check_lists(
    m: &Mixed<'_, 2>, index: &Index<'_>, words: &[u32], mut next: usize, vertices: &mut [Cursor],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for cursor in vertices.iter_mut() {
        observe(cancel)?;
        if !(cursor.wire && cursor.wall) { continue; }
        let n = *words.get(next).ok_or_else(rejected)? as usize;
        cursor.offset = next;
        next = next.checked_add(2).and_then(|pos| pos.checked_add(n)).ok_or_else(capacity_error)?;
        require(n != 0 && next <= words.len())?;
    }
    require(next == words.len())?;
    // 顺原边序逐点消费。一个原边在切口两侧或辅助切口上出现多次仍只占一个位置。
    for pass in m.a.occurrences.as_slice() {
        observe(cancel)?;
        if pass.fragment >= m.split { continue; }
        let source = m.f.pieces.as_slice()[pass.fragment].source;
        let closed = index.piece(source).ok_or_else(rejected)?.closed;
        for v in m.a.atoms.as_slice()[pass.atom].ends {
            let c = &mut vertices[v];
            if !c.wire || c.prior == Some(source) { continue; }
            require(c.prior.is_none_or(|earlier| earlier < source))?;
            require(c.used < words[c.offset] as usize && words[c.offset + 1] as usize == closed)?;
            require(words[c.offset + 2 + c.used] as usize == source)?;
            c.prior = Some(source);
            c.used += 1;
        }
    }
    for c in vertices {
        observe(cancel)?;
        require(c.offset == 0 || c.used == words[c.offset] as usize)?;
    }
    Ok(())
}
