//! 由冻结的逐原边结果反查每条单调片。缺失记录也必须证明严格超限。
use super::*;
use crate::algebraic::general::metric::stroke_check::StrokeCheck;
use core::cmp::Ordering::{Equal,Greater,Less};

/// @pre 原始输入、实际闭盒、单调片、原始分类及端点归属已经核验。
/// @post 表外片严格超限，表中记录逐片核下界、逐原边取见证。零径空行。
/// @complexity K 对扩大闭盒候选、U 条冻结记录。除索引访问和位长外，
/// O(N+U+K log(U+1)) 时间及 U 个见证位。检查独占暂存，不生成最小码。
pub(super) fn verify<T:Row>(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, index:&PublishedRegionConnectivity<'_>,
    items:&[T], words:&[u32], limit:u32, ledger:&ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let n = items.len();
    require(grid.count()==n && !f.pieces.as_slice().is_empty())?;
    let base = n.checked_add(1).ok_or_else(capacity_error)?;
    let (offsets,rows) = words.split_at_checked(base).ok_or_else(rejected)?;
    let count = rows.len()/3;
    require(rows.len()%3==0 && offsets[0]==0 && offsets[n] as usize==count)?;
    for (q,w) in offsets.windows(2).enumerate() {
        observe(cancel)?;
        let (a,b) = (w[0] as usize,w[1] as usize);
        require(a<=b && b<=count)?;
        if items[q].diameter()==0 { require(a==b)?; }
        let mut last = None;
        for row in rows[3*a..3*b].chunks_exact(3) {
            observe(cancel)?;
            let source = row[0] as usize;
            require(index.piece(source).is_some() && last.is_none_or(|prev| prev<source))?;
            last = Some(source);
            require(match row[1] {
                0 => row[2]==0,
                1 => row[2]<=limit,
                2 => row[2]<limit,
                _ => false,
            })?;
        }
    }
    let mut seen = filled(ledger,count,false,cancel)?;
    let mut test = StrokeCheck::new(ledger,cancel)?;
    grid.visit(true,ledger,cancel,|edge,q,_| {
        let item = items[q];
        if item.diameter()==0 { return Ok(()); }
        let source = f.pieces.as_slice()[edge].source;
        let end = offsets[q+1] as usize;
        let mut lo = offsets[q] as usize;
        let mut hi = end;
        while lo<hi {
            let mid = lo+(hi-lo)/2;
            if (rows[3*mid] as usize)<source { lo=mid+1; } else { hi=mid; }
        }
        let mut cmp = |m| item.check(&mut test,g,f,edge,m);
        if lo==end || rows[3*lo] as usize!=source {
            return require(cmp(limit)?==Greater);
        }
        let (tag,m) = (rows[3*lo+1],rows[3*lo+2]);
        let proven = &mut seen.as_mut_slice()[lo];
        match tag {
            0 => { *proven |= cmp(0)?==Less; }
            1 => {
                // m=0 是只触，不能另有一片进入；正确值也不能另有更短片。
                let order = cmp(m)?;
                require(order!=Less)?;
                *proven |= order==Equal;
            }
            2 => {
                require(cmp(m)?==Greater)?;
                if !*proven { *proven = cmp(m+1)?==Less; }
            }
            _ => return Err(rejected()),
        }
        Ok(())
    })?;
    for &ok in seen.as_slice() { observe(cancel)?; require(ok)?; }
    Ok(())
}
