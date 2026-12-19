//! 从正无穷逆向恢复负法向邻线上的有向绕数，并逐个核对实际闭区间的端点。
use super::{proof::{self,Change}, table::Table, super::{
    candidate::Span, check::bind, result::Directory, scalar::compare, super::Arena,
}};
use crate::{PublishedRegionRef, error::{capacity_error,observe,rejected,require}};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;

/// @brief 参数真值与根序号组成严格全序。已核根计数加严格顺序证明无遗漏或重复。
/// @post 仅在同参数整组结算后核实绕数，允许同一顶点多支抵消。覆盖真边时保留共线段。
/// @complexity 核根后 O(H+K+U) 次精确操作，H 个候选根、K 个有效根、U 个输出区间。
pub(super) fn verify(
    w: &mut Arena<'_, '_>, source: PublishedRegionRef<'_>, inputs: [RationalInputLimbs<'_>;4],
    table: &Table<'_>, order: &[usize], rows: &[Span], words: &[u32],
) -> Result<usize> {
    let actual = Directory::read(words)?;
    bind(inputs,&actual,rows,|r| table.records(r),w.cancel)?;
    let (count,steps) = proof::prove(w,source,actual.frame()?.inputs(),table)?;
    let mut n = 0usize;
    for step in steps.as_slice() {
        observe(w.cancel)?;
        n += usize::from(step.is_some());
    }
    require(n == order.len())?;
    let mut last = None;
    for i in 0..actual.len() {
        observe(w.cancel)?;
        let [a,b] = actual.interval(i)?;
        let order = compare(w,a,b)?;
        require(order != Greater && actual.is_point(i)? == (order == Equal))?;
        if let Some(t) = last {require(compare(w,t,a)? == Less)?;}
        last = Some(b);
    }
    trace(w,table,order,&actual,steps.as_slice())?;
    Ok(count)
}

fn trace(
    w: &mut Arena<'_, '_>, table: &Table<'_>, order: &[usize], actual: &Directory<'_>, steps: &[Option<Change>],
) -> Result<()> {
    let read = |id: usize| {
        let root = table.roots.as_slice().get(id).ok_or_else(rejected)?;
        root.value.words(table.words())
    };
    let mut cursor = order.len();
    let mut row = actual.len();
    let (mut winding,mut cover) = (0i64,0i64);
    while cursor != 0 {
        observe(w.cancel)?;
        let mut id = order[cursor-1];
        let t = read(id)?;
        let right = winding != 0 || cover != 0;
        loop {
            observe(w.cancel)?;
            let delta = steps.get(id).copied().flatten().ok_or_else(rejected)?;
            winding = winding.checked_add(i64::from(delta.winding)).ok_or_else(capacity_error)?;
            cover = cover.checked_add(i64::from(delta.coverage)).ok_or_else(capacity_error)?;
            cursor -= 1;
            if cursor == 0 { break; }
            let prior = order[cursor-1];
            match compare(w,read(prior)?,t)? {
                Less => break,
                Equal if prior < id => id = prior,
                _ => return Err(rejected()),
            }
        }
        require((0..=1).contains(&winding) && (0..=1).contains(&cover))?;
        let left = winding != 0 || cover != 0;
        let index = row.checked_sub(1).ok_or_else(rejected)?;
        let [lo,hi] = actual.interval(index)?;
        // 每个参与根都是闭成员。左右开间隙为空，恰好要求对应一端在这里出现。
        require(compare(w,t,hi)? == if right {Less} else {Equal})?;
        require(compare(w,lo,t)? == if left {Less} else {Equal})?;
        if !left { row = index; }
    }
    require(row == 0 && winding == 0 && cover == 0)
}
