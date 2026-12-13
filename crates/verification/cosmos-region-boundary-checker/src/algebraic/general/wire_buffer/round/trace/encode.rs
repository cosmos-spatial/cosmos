//! 将已核游程的每个外露原子映射到片内顺序，按真实原料排序去重。
use super::*;
use cosmos_intersection::try_sort;
use boundary_trace::{Header, small};

pub(super) fn prepare<'l>(
    a: &Arrangement<'_>, b: &Boundary<'_>, runs: &Runs<'_>, f: &Fragments<'_>,
    sides: Option<boolean::Sides<'_, '_>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(PreparedResult<'l,u32>, BudgetedScratch<'l,bool>)> {
    let (words,selected) = draft(a,b,runs,f,sides,ledger,cancel)?;
    let index = boundary_trace::freeze(words, ledger, cancel, |frozen| {
        verify::check(a,b,runs,f,sides,frozen,selected.as_slice(),ledger,cancel)
    })?;
    Ok((index,selected))
}

/// @pre packing 已把每条游程和沿真实后继覆盖的连续原子绑定到最终规范片号。
/// @post 每个外露原子一行。原号按请求分侧，切点按已检排列的顶点序紧排。
pub(super) fn draft<'l>(
    a: &Arrangement<'_>, b: &Boundary<'_>, runs: &Runs<'_>, f: &Fragments<'_>,
    sides: Option<boolean::Sides<'_, '_>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(Buffer<'l,u32>, BudgetedScratch<'l,bool>)> {
    let Header { mut words, selected, rows, base } = boundary_trace::header(a, b, runs, ledger, cancel)?;
    let n = b.edges.len();
    let spans = small(n)?;

    if let Some(pair) = sides {
        pair.append(a,f,rows.as_slice(),spans,&mut words,ledger,cancel)?;
        return Ok((words,selected));
    }
    let mut pairs = Buffer::new(ledger,0)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let row = rows.as_slice()[pass.atom];
        if row != u32::MAX {
            pairs.push([row,small(f.pieces.as_slice()[pass.fragment].source)?],cancel)?;
        }
    }
    drop(rows);
    try_sort(pairs.as_mut_slice(), |x,y| { observe(cancel)?; Ok(x.cmp(y)) })?;
    let offsets = words.len();
    for _ in 0..=n {
        observe(cancel)?;
        words.push(0,cancel)?;
    }
    require(words.len() == base)?;
    let mut i = 0usize;
    for row in 0..spans {
        observe(cancel)?;
        let mut last = None;
        while let Some(&[r,source]) = pairs.as_slice().get(i) {
            observe(cancel)?;
            if r != row { break; }
            if last != Some(source) {
                words.push(source,cancel)?;
                last = Some(source);
            }
            i += 1;
        }
        require(last.is_some())?;
        let end = small(words.len()-base)?;
        words.as_mut_slice()[offsets+row as usize+1] = end;
    }
    require(i == pairs.len())?;
    Ok((words,selected))
}
