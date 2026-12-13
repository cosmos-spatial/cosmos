//! 用已核验的真实经过收集每一条余线和每个孤点的原始出现号。
use super::*;
use cosmos_intersection::try_sort;
use cosmos_memory::BufferLayout;
use cosmos_runtime::BudgetedBuffer;

pub(super) fn prepare<'l>(
    a: &Arrangement<'_>, f: &Fragments<'_>, curves: &[bool], points: &[bool], lengths: [usize;2],
    split: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PreparedResult<'l,u32>>> {
    let words = draft(a,f,curves,points,lengths[0],ledger,cancel)?;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    if words.len() == 0 {
        verify::empty(curves,points,cancel).map_err(validate)?;
        return Ok(None);
    }
    let n = words.len();
    let mut target = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(n as u64)?)?;
    let mut loan = target.loan();
    for chunk in words.as_slice().chunks(256) {
        observe(cancel)?;
        for &x in chunk { loan.append(x)?; }
    }
    drop(words);
    let frozen = target.freeze(n).map_err(|(e,_)| e)?;
    verify::check(a,f,curves,points,lengths,split,frozen.as_slice(),ledger,cancel).map_err(validate)?;
    frozen.try_prepare_shared().map(Some).map_err(|(e,_)| e)
}

fn small(n: usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }

/// @pre 入选原子与顶点已经按冻结的曲段与孤点顺序核对。cut 为左侧原始长度。
/// @post 对实际关联的经过按几何行、侧别、原号排序去重。总共至多三倍经过数。
pub(super) fn draft<'l>(
    a: &Arrangement<'_>, f: &Fragments<'_>, curves: &[bool], points: &[bool], cut: usize,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Buffer<'l,u32>> {
    let n = curves.len().checked_add(points.len()).ok_or_else(capacity_error)?;
    let mut ids = filled(ledger,n,usize::MAX,cancel)?;
    let mut rows = 0usize;
    let mut counts = [0usize;2];
    let mut i = 0;
    for (kind,bits) in [curves,points].into_iter().enumerate() {
        for &keep in bits {
            observe(cancel)?;
            if keep {
                ids.as_mut_slice()[i] = rows;
                counts[kind] += 1;
                rows += 1;
            }
            i += 1;
        }
    }
    if rows == 0 { return Buffer::new(ledger,0); }
    let mut keys = Buffer::new(ledger,0)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let source = f.pieces.as_slice()[pass.fragment].source;
        let (side,id) = if source < cut { (0,source) } else { (1,source-cut) };
        let [u,v] = a.atoms.as_slice()[pass.atom].ends;
        for pos in [pass.atom,curves.len()+u,curves.len()+v] {
            let row = ids.as_slice()[pos];
            if row != usize::MAX { keys.push([small(row)?,side,small(id)?],cancel)?; }
        }
    }
    drop(ids);
    try_sort(keys.as_mut_slice(),|a,b| { observe(cancel)?; Ok(a.cmp(b)) })?;

    let base = rows.checked_mul(2).and_then(|x|x.checked_add(3)).ok_or_else(capacity_error)?;
    let mut table = Buffer::new(ledger,base)?;
    table.extend(&[small(counts[0])?,small(counts[1])?],cancel)?;
    while table.len() < base { observe(cancel)?; table.push(0,cancel)?; }
    let mut cursor = 0;
    for row in 0..rows {
        for side in 0..2 {
            observe(cancel)?;
            let mut last = None;
            while let Some(&[r,s,id]) = keys.as_slice().get(cursor) {
                observe(cancel)?;
                if r as usize != row || s as usize != side { break; }
                if last != Some(id) { table.push(id,cancel)?; last = Some(id); }
                cursor += 1;
            }
            require(last.is_some())?;
            let end = small(table.len()-base)?;
            table.as_mut_slice()[3+2*row+side] = end;
        }
    }
    require(cursor == keys.len())?;
    Ok(table)
}
