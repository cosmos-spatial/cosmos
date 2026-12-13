//! 从实际经过反查冻结行。按曲段的规范端点检查连续拼接，不重放片内排序。
use super::*;

/// @pre 已核原边、原子实点序、材料覆盖及每个单调片的真实连续出现。
/// @post 每个线原子恰在所属边出现一次；两端和开部均与材料的真实邻接相符。
/// @complexity 线性扫描经过、原子和行，另对每条原边的首末点做精确比较。
pub(super) fn check<const N: usize>(
    g: &mut Geometry<'_, '_>, m: &Mixed<'_, N>, area: usize, selected: &[bool], words: &[u32],
    ledger: &ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let n = m.a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    require(selected.len() == n)?;
    let mut origin = filled(ledger, n, [usize::MAX; 2], cancel)?;
    let mut wall = filled(ledger, m.a.vertices.len(), false, cancel)?;
    for pass in m.a.occurrences.as_slice() {
        observe(cancel)?;
        let source = m.f.pieces.as_slice()[pass.fragment].source;
        let side = usize::from(source >= area);
        let entry = &mut origin.as_mut_slice()[pass.atom][side];
        require(*entry == usize::MAX)?;
        *entry = source;
        if side == 0 {
            for v in m.a.atoms.as_slice()[pass.atom].ends { wall.as_mut_slice()[v] = true; }
        }
    }

    let mut atoms = Buffer::new(ledger, 0)?;
    for (i, &[_, wire]) in origin.as_slice().iter().enumerate() {
        observe(cancel)?;
        require(selected[i] == (wire != usize::MAX))?;
        if wire != usize::MAX { atoms.push(i, cancel)?; }
    }
    let edges = m.f.blocks.as_slice().get(area..).ok_or_else(rejected)?;
    let table = Table::read(edges.len(), atoms.len(), words).ok_or_else(rejected)?;
    let mut seen = filled(ledger, atoms.len(), false, cancel)?;
    let mut next = 0;
    for (edge, block) in edges.iter().enumerate() {
        observe(cancel)?;
        let run = table.range(edge).ok_or_else(rejected)?;
        require(run.start == next)?;
        next = run.end;
        let [first, stop] = block.range;
        let mut prior = None;
        for i in run {
            observe(cancel)?;
            let row = table.row(i).ok_or_else(rejected)?;
            let atom_id = *atoms.as_slice().get(row.slot).ok_or_else(rejected)?;
            require(!seen.as_slice()[row.slot])?;
            seen.as_mut_slice()[row.slot] = true;
            let [material, source] = origin.as_slice()[atom_id];
            require(row.wire_edge == edge && source == block.source)?;
            // 按冻结几何取向，直线正序、圆弧逆时针。与生成侧的净方向独立。
            let atom = m.a.atoms.as_slice()[atom_id];
            let flip = usize::from(matches!(atom.arc, Some(ArcDirection::Clockwise)));
            let h = 2 * atom_id + flip;
            let (a, b) = (atom.ends[flip], atom.ends[flip ^ 1]);
            if let Some(end) = prior {
                require(end == a)?;
            } else {
                let start = m.f.pieces.as_slice()[first].endpoints[0];
                require(g.cmp_point(start, m.a.vertices.as_slice()[a])? == Ordering::Equal)?;
            }
            prior = Some(b);

            let left = m.coverage.scores(h)[0] > 0;
            let right = m.coverage.scores(h ^ 1)[0] > 0;
            let expected = if material != usize::MAX {
                require(left != right)?;
                require(row.boundary == Some(WireBoundaryMatch { piece: material, same_direction: left }))?;
                Location::Boundary
            } else {
                require(left == right && row.boundary.is_none())?;
                if right { Location::Interior } else { Location::Exterior }
            };
            require(row.location == expected)?;
            for (v, reported) in [a, b].into_iter().zip(row.endpoints) {
                let actual = if wall.as_slice()[v] { Location::Boundary } else { expected };
                require(reported == actual)?;
            }
        }
        let terminal = m.f.pieces.as_slice()[stop - 1].endpoints[1];
        let end = prior.ok_or_else(rejected)?;
        require(g.cmp_point(terminal, m.a.vertices.as_slice()[end])? == Ordering::Equal)?;
    }
    // 行数等于线原子数且没有重复秩，故每个几何槽恰好绑定一次。
    require(next == atoms.len())
}
