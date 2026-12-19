//! 两份同帧闭集的最近位置和距离判限。所有选择均以参数真值进行。
use super::{Metric, rows::{scale,width}};
use crate::line_frame::Arithmetic;
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 分离时，较早结束的一行与对侧后继只会更远。相交时两起点中较大者为最早共点。
/// 闭包只可保留原端点和比较次序。本对导入的算术值均由 scoped 收回。
fn scan<K: Arithmetic,R: Metric<K>>(
    w: &mut K, [a,b]: [R;2], cancel: CancellationToken<'_>,
    mut visit: impl FnMut(&mut K,[R::End;2]) -> Result<()>,
) -> Result<()> {
    let (mut i,mut j) = (0,0);
    while i<a.count() && j<b.count() {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let (x,y) = (a.row(i)?,b.row(j)?);
        let pair = if R::compare(w,x[1],y[0])? == Less {
            i += 1;
            [x[1],y[0]]
        } else if R::compare(w,y[1],x[0])? == Less {
            j += 1;
            [y[1],x[0]]
        } else {
            let at = if R::compare(w,x[0],y[0])? == Greater { x[0] } else { y[0] };
            return R::scoped(w,|ctx| visit(ctx,[at;2]));
        };
        R::scoped(w,|ctx| visit(ctx,pair))?;
    }
    Ok(())
}

/// @brief 按参数宽度、较小端依次取最小，公共正尺度不影响次序。
/// @pre 已核同帧目录。端点是借用记录，生命周期覆盖实际冻结与核验。
/// @post 任一空源返回 None。相交返回最早共点，取消或失败不返回临时最优值。
/// @complexity 总计 N 行时 O(N+1) 次精确操作，活动游标和候选个数恒定。
/// @thread_safety 同步独占算术区。局部值不跨对保留。
pub fn closest<K: Arithmetic,R: Metric<K>>(
    w: &mut K, inputs: [R;2], cancel: CancellationToken<'_>,
) -> Result<Option<[R::End;2]>> {
    let mut best: Option<[R::End;2]> = None;
    scan(w,inputs,cancel,|w,pair| {
        if let Some(old) = best {
            let next = width::<K,R>(w,pair)?;
            let prior = width::<K,R>(w,old)?;
            let order = w.compare(next,prior)?;
            if order == Greater || order == Equal && R::compare(w,pair[0],old[0])? != Less {
                return Ok(());
            }
        }
        best = Some(pair);
        Ok(())
    })?;
    Ok(best)
}

/// @brief 直接取所有仍可能最优的间距与纳米限值比较的最小次序。
/// @pre 方向非零，帧相同。每段的物理距离是参数宽度乘方向模。
/// @post 任一输入为空时无值。只返回比较结果，失败和取消不交付。
/// @complexity 总计 N 行时 O(N+1) 次精确操作，另计实际幅值与根式运算成本。
/// @thread_safety 同步独占算术区，保留方向模和限值的前缀，逐对回收派生值。
pub fn threshold<K: Arithmetic,R: Metric<K>>(
    w: &mut K, inputs: [R;2], limit_nm: u64, cancel: CancellationToken<'_>,
) -> Result<Option<Ordering>> {
    if inputs.iter().any(|p| p.count()==0) { return Ok(None); }
    let scale = scale(w,inputs[0])?;
    let limit = R::integer(w,limit_nm)?;
    let mut best = None;
    scan(w,inputs,cancel,|w,pair| {
        let value = width::<K,R>(w,pair)?;
        let distance = w.mul(value,scale)?;
        best = Some(best.unwrap_or(Greater).min(w.compare(distance,limit)?));
        Ok(())
    })?;
    Ok(best)
}
