//! 独立从两路最大起点向左核对最小间距和并列选择。
use super::super::{
    rows::{records,Span},
    PublishedAlgebraicProjection as Image, check::{bind,same_frame}, result::Directory,
    scalar::{compare,import}, super::{Arena,Scalar},
};
use crate::error::{observe,rejected,require};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::Result;

type Pair<'a> = [&'a [u32];2];

/// @brief 逆序归并所有起点，只消费相邻异源行，不使用正向淘汰轨迹。
/// @pre 两源已发布且帧相同。闭行按真值严格分离。
/// @post 若左行覆盖右行起点，左行和其后首个异源行已在不晚于该起点处接触。
/// 若全体分离，最近异源对中间不能插入其他行，否则存在更短异源对。
/// @complexity 每行出队一次，常数个活动索引，另计各次根式比较及消费开销。
/// @thread_safety 冻结源只读，核验工作区在每次相邻对消费结束后回退。
fn reverse(
    w: &mut Arena<'_,'_>, inputs: [&Image;2],
    mut visit: impl FnMut(&mut Arena<'_,'_>,Pair<'_>) -> Result<()>,
) -> Result<()> {
    let dirs = [Directory::read(inputs[0].0.as_slice())?,Directory::read(inputs[1].0.as_slice())?];
    let mut count = [dirs[0].len(),dirs[1].len()];
    let mut previous: Option<(usize,Pair<'_>)> = None;
    let mark = w.mark();
    while count != [0,0] {
        observe(w.cancel)?;
        let (side,row) = match (count[0].checked_sub(1),count[1].checked_sub(1)) {
            (Some(i),Some(j)) => {
                let (a,b) = (dirs[0].interval(i)?,dirs[1].interval(j)?);
                if compare(w,a[0],b[0])? == Greater { (0,a) } else { (1,b) }
            }
            (Some(i),None) => (0,dirs[0].interval(i)?),
            (None,Some(j)) => (1,dirs[1].interval(j)?),
            (None,None) => return Err(rejected()),
        };
        count[side]-=1;
        if let Some((other,right)) = previous && side != other {
            let pair = if compare(w,row[1],right[0])? == Less { [row[1],right[0]] } else { [right[0];2] };
            visit(w,pair)?;
            w.trim(mark);
        }
        previous = Some((side,row));
    }
    Ok(())
}

/// 实际交付次序不大于任何相邻异源对的次序，且至少一对达值。
/// 逐轴求位移再相加平方，不求方向模。限值先转入精确整数再平方，覆盖 u64::MAX。
pub(super) fn threshold(
    w: &mut Arena<'_,'_>, inputs: [&Image;2], limit: u64, actual: Option<Ordering>,
) -> Result<()> {
    if inputs.iter().any(|p| p.interval_count()==0) { return require(actual.is_none()); }
    let actual = actual.ok_or_else(rejected)?;
    let [x,y] = inputs[1].frame()?.direction;
    let dx = Scalar([w.rational(x.0)?,1]);
    let dy = Scalar([w.rational(y.0)?,1]);
    let limit2 = Scalar::integer(w,i128::from(limit))?.square(w)?;
    let mut found = false;
    reverse(w,inputs,|w,[left,right]| {
        let (a,b) = (import(w,left)?,import(w,right)?);
        let axis = |w: &mut Arena<'_,'_>, u: Scalar| -> Result<Scalar> {
            let (end,start) = (b.mul(w,u)?,a.mul(w,u)?);
            end.sub(w,start)?.square(w)
        };
        let (x,y) = (axis(w,dx)?,axis(w,dy)?);
        let order = x.add(w,y)?.compare(w,limit2)?;
        require(actual<=order)?;
        found |= actual==order;
        Ok(())
    })?;
    require(found)
}

/// 以实际目录的 [a,b] 核验所有候选 [c,d]。宽度次序等价于 b+c 与 d+a 的次序。
/// 等宽时较小端不能更晚，两端都须在同一相邻异源对上达值。
pub(super) fn closest(
    w: &mut Arena<'_,'_>, inputs: [&Image;2], selected: Option<Span<'_>>, words: &[u32],
) -> Result<()> {
    let out = Directory::read(words)?;
    bind(inputs[0].frame()?.inputs(),&out,selected.as_slice(),records,w.cancel)?;
    require(same_frame(out.frame()?.inputs(),inputs[1].frame()?,w.cancel)?)?;
    if inputs.iter().any(|p| p.interval_count()==0) { return require(out.len()==0); }
    require(out.len()==1)?;
    let [left,right] = out.interval(0)?;
    let kind = compare(w,left,right)?;
    require(kind!=Greater && out.is_point(0)? == (kind==Equal))?;
    let (a,b) = (import(w,left)?,import(w,right)?);
    let mut found = false;
    reverse(w,inputs,|w,[l,r]| {
        let (c,d) = (import(w,l)?,import(w,r)?);
        let (x,y) = (b.add(w,c)?,d.add(w,a)?);
        let order = x.compare(w,y)?;
        require(order!=Greater)?;
        if order==Equal {
            let anchor = a.compare(w,c)?;
            require(anchor!=Greater)?;
            if anchor==Equal && b.compare(w,d)?==Equal { found = true; }
        }
        Ok(())
    })?;
    require(found)
}
