//! 从原片所属侧及核验过的原始次序推进真实几何的游标。此路径不使用生产的排序键。
use super::*;
use directory::Table;

/// 没有目录时分别检查两组选择，避免空索引掩盖实际接触。
pub(super) fn empty(curves: &[bool], points: &[bool], cancel: CancellationToken<'_>) -> Result<()> {
    for &include in curves.iter().chain(points) {
        observe(cancel)?;
        require(!include)?;
    }
    Ok(())
}

/// @pre 每个原片的实际经过已独立核验，原片包含各自所在侧的完整原始出现号。
/// @post 每列非空、严格递增、正确换算为该侧原号。所有经过及每一条目录项均核销。
/// @complexity O(E+V+P) 时间，按原子、顶点和两列游标线性计量。
pub(super) fn check(
    a: &Arrangement<'_>, f: &Fragments<'_>, curves: &[bool], points: &[bool], lengths: [usize;2],
    split: usize, words: &[u32], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(curves.len() == a.atoms.len() && points.len() == a.vertices.len())?;
    let t = Table::read(words).ok_or_else(rejected)?;
    let rows = t.curves + t.points;
    require(rows != 0 && t.offsets[0] == 0 && t.offsets[2*rows] as usize == t.labels.len())?;
    for w in t.offsets.windows(2) {
        observe(cancel)?;
        require(w[0] < w[1])?;
    }
    let mut atom_row = filled(ledger,curves.len(),usize::MAX,cancel)?;
    let mut vertex_row = filled(ledger,points.len(),usize::MAX,cancel)?;
    let mut next = 0;
    for (i,&take) in curves.iter().enumerate() {
        observe(cancel)?;
        if take { atom_row.as_mut_slice()[i] = next; next += 1; }
    }
    require(next == t.curves)?;
    for (i,&take) in points.iter().enumerate() {
        observe(cancel)?;
        if take { vertex_row.as_mut_slice()[i] = next; next += 1; }
    }
    require(next == rows)?;

    let mut positions = filled(ledger, 2*rows, 0usize, cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let side = usize::from(pass.fragment >= split);
        let origin = f.pieces.as_slice()[pass.fragment].source;
        let id = origin.checked_sub([0,lengths[0]][side]).ok_or_else(rejected)?;
        require(id < lengths[side])?;
        let mut consume = |row: usize| -> Result<()> {
            if row == usize::MAX { return Ok(()); }
            let actual = t.row(row).ok_or_else(rejected)?[side];
            let pos = &mut positions.as_mut_slice()[2*row+side];
            if *pos != 0 {
                let last = actual[*pos-1] as usize;
                if last == id { return Ok(()); }
                require(last < id)?;
            }
            require(actual.get(*pos).is_some_and(|&v| v as usize == id))?;
            *pos += 1;
            Ok(())
        };
        consume(atom_row.as_slice()[pass.atom])?;
        for vertex in a.atoms.as_slice()[pass.atom].ends {
            consume(vertex_row.as_slice()[vertex])?;
        }
    }
    for (column,&count) in positions.as_slice().iter().enumerate() {
        observe(cancel)?;
        require(count == (t.offsets[column+1]-t.offsets[column]) as usize)?;
    }
    Ok(())
}
