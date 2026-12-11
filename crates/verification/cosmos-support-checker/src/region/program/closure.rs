use super::*;
use cosmos_intersection::try_sort;

#[derive(Clone, Copy)]
struct Incidence {
    key: [usize; 2],
    outgoing: bool,
}

pub(super) fn control_bytes() -> usize {
    size_of::<(
        [BudgetedScratch<'_, Incidence>; 2], [BudgetedScratch<'_, Option<usize>>; 2],
        [Incidence; 6], [Option<&Incidence>; 3], [core::ops::Range<usize>; 3],
        [Result<usize>; 6], [usize; 20], [Result<i128>; 4], [i128; 8], [Result<()>; 5],
    )>()
}

/// 所有同角色的真实有向子边在每个顶点入出平衡。顶点周环生成平面对偶闭路，
/// 结合每条子边绑定真实左右面及同面桥的零贡献，树路径积分才可扩展到非树边。
pub(super) fn verify(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    weighted: Option<(&[usize], &[Option<i64>])>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let faces = candidate.faces();
    let skeleton = faces.components();
    let events = skeleton.rotation().events();
    let roles = candidate.contour_owners();
    let mut capacity = 0usize;
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let mut count = 0usize;
        let mut claims = events.edge_sources(atom).ok_or_else(rejected)?;
        while claims.checked_next()?.is_some() {
            observe(cancel)?;
            count += 1;
        }
        let splits = skeleton.subedges(atom).ok_or_else(rejected)?.len();
        let rows = count.checked_mul(splits).and_then(|n| n.checked_mul(2)).ok_or_else(overflow)?;
        capacity = capacity.checked_add(rows).ok_or_else(overflow)?;
    }
    let mut entries = BudgetedScratch::try_allocate(ledger, capacity)?;
    let mut seen = slots::<Option<usize>>(ledger, candidate.input_count(), cancel)?;
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        for child in skeleton.subedges(atom).ok_or_else(rejected)? {
            observe(cancel)?;
            let half = child.checked_mul(2).ok_or_else(overflow)?;
            let edge = skeleton.half_edge(half).ok_or_else(rejected)?;
            let [left, right] = faces.half_edge_faces(half).ok_or_else(rejected)?;
            let reverse = faces.half_edge_faces(half ^ 1).ok_or_else(rejected)?;
            require(edge.atom == atom && edge.direction == SourceDirection::Forward && reverse == [right, left])?;
            let [start, end] = edge.endpoints;
            let mut delta = 0i128;
            let mut claims = events.edge_sources(atom).ok_or_else(rejected)?;
            while let Some((source, direction)) = claims.checked_next()? {
                observe(cancel)?;
                let role = role(events, roles, source)?;
                let stamp = seen.as_mut_slice().get_mut(role).ok_or_else(rejected)?;
                require(stamp.replace(half) != Some(half) && left != right)?;
                let forward = direction == SourceDirection::Forward;
                entries.push(Incidence { key: [start, role], outgoing: forward })?;
                entries.push(Incidence { key: [end, role], outgoing: !forward })?;
                if let Some((weights, _)) = weighted {
                    let weight = i128::try_from(*weights.get(role).ok_or_else(rejected)?).map_err(|_| overflow())?;
                    delta = if forward { delta.checked_add(weight) } else { delta.checked_sub(weight) }.ok_or_else(overflow)?;
                }
            }
            if let Some((_, counts)) = weighted {
                let value = |face| counts.get(face).copied().flatten().map(i128::from).ok_or_else(rejected);
                require(value(left)? - value(right)? == delta)?;
            }
        }
    }
    require(entries.as_slice().len() == capacity)?;
    try_sort(entries.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok(a.key.cmp(&b.key))
    })?;
    let mut cursor = 0;
    let rows = entries.as_slice();
    while let Some(first) = rows.get(cursor) {
        let mut outgoing = 0usize;
        let mut incoming = 0usize;
        while let Some(row) = rows.get(cursor).filter(|row| row.key == first.key) {
            observe(cancel)?;
            if row.outgoing { outgoing += 1; } else { incoming += 1; }
            cursor += 1;
        }
        require(outgoing == incoming)?;
    }
    Ok(())
}
