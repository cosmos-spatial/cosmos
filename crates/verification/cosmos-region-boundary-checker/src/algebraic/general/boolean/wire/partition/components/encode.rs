//! 开面值与命中列表的生成。只给同时落在线集与材料边界上的顶点建立附表。
use super::*;

fn small(n: usize) -> Result<u32> { n.try_into().map_err(|_| capacity_error()) }
fn score(n: usize) -> Result<i64> { n.try_into().map_err(|_| capacity_error()) }

/// @pre 各边的开分量、闭分量与右侧补集号来自已检查的连通目录。
/// @post 材料面取 (开编号+1, 闭编号+1)，补集取 (0, 补集号)。无界面为零。
/// @note 第一列唯一决定成员关系。第二列差可为负或零，不能用作成员位。
pub(super) fn arrange_indexed<'l>(
    g: &mut Geometry<'l, '_>, wire: &PublishedSupport, index: &Index<'_>, ledger: &'l ResourceLedger,
) -> Result<Mixed<'l, 2>> {
    arrange_by(g, wire, index, ledger, None)
}

pub(super) fn arrange_by<'l>(
    g: &mut Geometry<'l, '_>, wire: &PublishedSupport, index: &Index<'_>, ledger: &'l ResourceLedger,
    intervals: Option<intervals::Directory<'_>>,
) -> Result<Mixed<'l, 2>> {
    arrange_with(g, wire, index.source(), ledger, intervals, |g, f, a, deltas| {
        let construct = cancel_at(ErrorStage::CandidateConstruction);
        let validate = cancel_at(ErrorStage::CandidateValidation);
        let cancel = g.eval.cancel;
        let mut weights = filled(ledger, a.atoms.len(), [0i64; 2], cancel).map_err(construct)?;
        for pass in a.occurrences.as_slice() {
            observe(cancel).map_err(construct)?;
            let source = f.pieces.as_slice()[pass.fragment].source;
            if source >= index.piece_count() { continue; }
            let ids = index.piece(source).ok_or_else(rejected)?;
            let sign = deltas[pass.atom][0];
            let inside = score(ids.interior)?.checked_add(1).ok_or_else(capacity_error)?;
            let closed = score(ids.closed)?.checked_add(1).ok_or_else(capacity_error)?;
            let difference = closed.checked_sub(score(ids.complement)?).ok_or_else(capacity_error)?;
            weights.as_mut_slice()[pass.atom] = [
                inside.checked_mul(sign).ok_or_else(capacity_error)?,
                difference.checked_mul(sign).ok_or_else(capacity_error)?,
            ];
        }
        let delta = |i: usize| weights.as_slice()[i];
        let limits = [score(index.interior_count())?, score(index.closed_count().max(index.hole_count()))?];
        let c = Coverage::build_with(g, f, a, ledger, 0b1010, delta).map_err(construct)?;
        c.verify_with(g, a, f, ledger, |[inside, _]| inside, limits, delta).map_err(validate)?;
        Ok(c)
    })
}

/// 头部每个几何秩占四字。前两字为开面值或共边的闭号和原边号，后两字为端点偏移。
/// 非边界端点取偏移零，沿用开部。其余端点共用尾部的 [数量, 闭号, 各边号...]。
pub(super) fn draft<'l>(
    m: &Mixed<'_, 2>, index: &Index<'_>, count: usize, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Buffer<'l, u32>> {
    let mut touched = filled(ledger, m.a.vertices.len(), false, cancel)?;
    let atoms = m.a.atoms.as_slice();
    for (atom, &[_, wire]) in atoms.iter().zip(m.deltas.as_slice()) {
        observe(cancel)?;
        if wire != 0 {
            for v in atom.ends { touched.as_mut_slice()[v] = true; }
        }
    }
    let mut hits = Buffer::new(ledger, 0)?;
    let mut wall = filled(ledger, atoms.len(), usize::MAX, cancel)?;
    for pass in m.a.occurrences.as_slice() {
        observe(cancel)?;
        if pass.fragment >= m.split { break; }
        let source = m.f.pieces.as_slice()[pass.fragment].source;
        wall.as_mut_slice()[pass.atom] = source;
        for v in atoms[pass.atom].ends {
            if touched.as_slice()[v] { hits.push([v, source], cancel)?; }
        }
    }
    cosmos_intersection::try_sort(hits.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok(a.cmp(b))
    })?;
    let head = count.checked_mul(4).ok_or_else(capacity_error)?;
    let mut words = Buffer::new(ledger, head)?;
    for _ in 0..head { words.push(0, cancel)?; }
    let mut offsets = filled(ledger, m.a.vertices.len(), 0u32, cancel)?;
    let mut last = None;
    for &[v, source] in hits.as_slice() {
        observe(cancel)?;
        if last == Some([v, source]) { continue; }
        if offsets.as_slice()[v] == 0 {
            let ids = index.piece(source).ok_or_else(rejected)?;
            offsets.as_mut_slice()[v] = small(words.len())?;
            words.extend(&[0, small(ids.closed)?], cancel)?;
        }
        let n = &mut words.as_mut_slice()[offsets.as_slice()[v] as usize];
        *n = n.checked_add(1).ok_or_else(capacity_error)?;
        words.push(small(source)?, cancel)?;
        last = Some([v, source]);
    }

    let mut rows = words.as_mut_slice()[..head].chunks_exact_mut(4);
    for (i, &[material, wire]) in m.deltas.as_slice().iter().enumerate() {
        observe(cancel)?;
        if wire == 0 { continue; }
        let [a, b] = if material == 0 {
            let [a, b] = m.coverage.scores(2 * i);
            [u32::try_from(a).map_err(|_| capacity_error())?, u32::try_from(b).map_err(|_| capacity_error())?]
        } else {
            let k = wall.as_slice()[i];
            [small(index.piece(k).ok_or_else(rejected)?.closed)?, small(k)?]
        };
        let mut ends = atoms[i].ends;
        if wire < 0 { ends.swap(0, 1); }
        let [start, end] = ends.map(|v| offsets.as_slice()[v]);
        rows.next().ok_or_else(rejected)?.copy_from_slice(&[a, b, start, end]);
    }
    require(rows.next().is_none())?;
    Ok(words)
}
