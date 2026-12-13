//! 直接核查冻结距离的上下界。检查端不生成距离区间或执行二分。
use super::*;
use crate::{Disk,algebraic::general::metric::disk::DiskTest};
use core::cmp::Ordering::{Less,Equal,Greater};

/// @pre 非空目标。扩展闭盒及原直径的整盘分类均已核验。
/// @post 正间距的确值要有达到等号的原片。开区间须全部高于下界且存在一片低于上界。
/// 未访问片的间距严格大于搜索上限。相遇时闭盘距为零，由原盘核验保证。
/// @complexity 每对候选至多两次阈值判别。按盘计一个见证位，随本次调用归还。
pub(super) fn verify(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, disks:&[Disk], kinds:&[u32],
    words:&[u32], limit:u32, ledger:&ResourceLedger,
) -> Result<()> {
    let mut test = DiskTest::new(ledger,g.eval.cancel)?;
    bounds(g,f,grid,disks.len(),kinds,words,limit,ledger,
        |i| disks[i].diameter_nm,|edge,q,m| test.check_at(g,f,edge,disks[q],m))
}

/// 原始材料分类已通过独立核验。仅用原始输入验证冻结的整数上下界。
pub(super) fn bounds(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, n:usize, kinds:&[u32],
    words:&[u32], limit:u32, ledger:&ResourceLedger, diameter:impl Fn(usize)->u32,
    mut compare:impl FnMut(usize,usize,u32)->Result<Ordering>,
) -> Result<()> {
    require(!f.pieces.as_slice().is_empty() && grid.count()==n && kinds.len()==n)?;
    require(words.len()==n.checked_mul(2).ok_or_else(capacity_error)?)?;
    let cancel = g.eval.cancel;
    let mut proven = filled(ledger,n,false,cancel)?;
    for (i,pair) in words.chunks_exact(2).enumerate() {
        observe(cancel)?;
        let [tag,m] = [pair[0],pair[1]];
        let value = &mut proven.as_mut_slice()[i];
        if diameter(i)==0 {
            require(kinds[i]==0 && [tag,m]==[0,0])?;
            *value = true;
        } else if matches!(kinds[i],2..=4) {
            require([tag,m]==[1,0])?;
            *value = true;
        } else {
            require(matches!(kinds[i],1|5))?;
            match tag {
                1 => require(m>0 && m<=limit)?,
                2 => require(m<limit)?,
                3 => { require(m==0)?; *value = true; }
                _ => return Err(rejected()),
            }
        }
    }
    grid.visit(true,ledger,cancel,|edge,q,_| {
        if !matches!(kinds[q],1|5) { return Ok(()); }
        let [tag,m] = [words[2*q],words[2*q+1]];
        let target = if tag==3 { limit } else { m };
        let cmp = compare(edge,q,target)?;
        if tag==1 {
            require(cmp!=Less)?;
            if cmp==Equal { proven.as_mut_slice()[q] = true; }
        } else {
            require(cmp==Greater)?;
            // 即使已经找到上界见证，后续片仍须逐一满足严格下界。
            if tag==2 && !proven.as_slice()[q] && compare(edge,q,m+1)?==Less {
                proven.as_mut_slice()[q] = true;
            }
        }
        Ok(())
    })?;
    for &yes in proven.as_slice() { observe(cancel)?; require(yes)?; }
    Ok(())
}
