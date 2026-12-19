//! 从一份有序目录选最小正占用或最小内部间隙，不构造额外投影。
use super::{Metric, ProjectionWidthKind as Kind, rows::{scale,width}};
use crate::line_frame::Arithmetic;
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

struct Best<T> {
    index: usize,
    count: usize,
    ends: [T;2],
}

/// @brief 按帧的参数次序选择最小正宽度，保留最早位置并累计同宽者。
/// @pre 原目录各行严格分离，方向非零，限值为整纳米。内部间隙按左行编号。
/// @post 交付原始下标、并列总数和真实宽度与限值的次序。无可选行时为 None。
/// 失败与取消不交付中间最优值。单点分隔两侧空隙，自身不形成正占用。
/// @complexity N 行时 O(N+1) 次精确操作，常量个借用端点，另计位长及根式消元。
/// @thread_safety 同步只读原件。最优记录只保留原端点，活动算术索引不跨行。
pub fn minimum_width<K: Arithmetic,R: Metric<K>>(
    w: &mut K, source: R, kind: Kind, limit_nm: u64, cancel: CancellationToken<'_>,
) -> Result<Option<(usize,usize,Ordering)>> {
    let n = source.count();
    let mut best: Option<Best<R::End>> = None;
    let mut previous = None;
    for i in 0..n {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let [a,b] = source.row(i)?;
        let (index,ends) = match kind {
            Kind::Occupied => {
                match R::compare(w,a,b)? {
                    Equal => continue,
                    Greater => return Err(Error::new(ErrorCode::CandidateRejected)),
                    Less => (i,[a,b]),
                }
            }
            Kind::InternalGap => {
                let Some((index,left)) = previous.replace((i,b)) else { continue; };
                (index,[left,a])
            }
        };
        if let Some(prior) = best.as_mut() {
            R::scoped(w,|ctx| {
                let x = width::<K,R>(ctx,ends)?;
                let y = width::<K,R>(ctx,prior.ends)?;
                match ctx.compare(x,y)? {
                    Less => *prior = Best {index,count:1,ends},
                    Equal => prior.count = prior.count.checked_add(1)
                        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?,
                    Greater => {}
                }
                Ok(())
            })?;
        } else {
            best = Some(Best {index,count:1,ends});
        }
    }
    let Some(hit) = best else { return Ok(None); };
    // 同帧所有候选共用正尺度。确定最优项后才需要构造方向模。
    let factor = scale(w,source)?;
    let limit = R::integer(w,limit_nm)?;
    let value = width::<K,R>(w,hit.ends)?;
    let distance = w.mul(value,factor)?;
    Ok(Some((hit.index,hit.count,w.compare(distance,limit)?)))
}
