use crate::error::{observe, rejected};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering::{self, Equal, Greater, Less};

const SKEW: usize = 16;

pub(super) fn large_role(lengths: [usize; 2]) -> Option<usize> {
    let large = usize::from(lengths[1] > lengths[0]);
    let small = lengths[1 - large];
    (small != 0 && lengths[large] / small >= SKEW).then_some(large)
}

/// @brief 在两份真实严格有序的点目录中，以小侧每个精确键划分大侧未搬运的后缀。
/// @pre 比较器始终按原左、右次序，等键为候选拒绝。
/// @post 不改变原源号与实际点号。各次确定的同侧小于区间逐项搬运并观察取消。
/// @complexity 大、小侧分别 H、S 个键，按相邻插入位移 d_i 做 O(Σ log(d_i+2))
/// 次精确比较和 O(H+S) 次搬运，只保留常数控制槽。
pub(super) fn visit(
    lengths: [usize; 2], large: usize, cancel: CancellationToken<'_>,
    compare: &mut impl FnMut(usize, usize) -> Result<Ordering>,
    emit: &mut impl FnMut(usize, usize) -> Result<()>,
) -> Result<()> {
    let small = 1 - large;
    let end = lengths[large];
    let mut next = 0;
    for j in 0..lengths[small] {
        observe(cancel)?;
        let bound = lower_bound(next, end, cancel, |i| {
            if large == 0 { compare(i, j) } else { compare(j, i).map(Ordering::reverse) }
        })?;
        for i in next..bound {
            observe(cancel)?;
            emit(large, i)?;
        }
        observe(cancel)?;
        emit(small, j)?;
        next = bound;
    }
    for i in next..end {
        observe(cancel)?;
        emit(large, i)?;
    }
    Ok(())
}

fn lower_bound(
    mut first: usize, end: usize, cancel: CancellationToken<'_>,
    mut compare: impl FnMut(usize) -> Result<Ordering>,
) -> Result<usize> {
    let mut last = end;
    let mut span = 1usize;
    while first < end {
        observe(cancel)?;
        let probe = first + span.min(end - first) - 1;
        match compare(probe)? {
            Less => {
                first = probe + 1;
                span = span.saturating_mul(2);
            }
            Greater => { last = probe; break; }
            Equal => return Err(rejected()),
        }
    }
    // last 是已知大于小侧键的位置，或不参与比较的末尾哨兵。
    while first < last {
        observe(cancel)?;
        let middle = first + (last - first) / 2;
        match compare(middle)? {
            Less => first = middle + 1,
            Greater => last = middle,
            Equal => return Err(rejected()),
        }
    }
    Ok(first)
}
