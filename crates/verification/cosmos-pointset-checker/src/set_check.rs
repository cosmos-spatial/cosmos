use core::cmp::Ordering::{Equal, Greater, Less};

use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};

use crate::{
    PointSetOperation::{Difference, Intersection, SymmetricDifference, Union},
    PointSetOperationAdmission,
    bounds::{CHUNK, count64, observe},
    point::unpack,
};

pub(crate) struct Membership<'a> {
    remaining: &'a [u64],
    skipped: usize,
}

impl<'a> Membership<'a> {
    fn new(remaining: &'a [u64]) -> Self {
        Self { remaining, skipped: 0 }
    }

    /// 探针按有符号字典序严格递增。只略过比当前探针小的输入，已略过
    /// 的点不可能命中后续探针。长跨度每略过 256 个点观察一次取消。
    fn includes(
        &mut self,
        xy: (i32, i32),
        cancel: CancellationToken<'_>,
        #[cfg(test)] before_skip_checkpoint: &mut impl FnMut(usize),
    ) -> Result<bool> {
        while let Some((&word, tail)) = self.remaining.split_first() {
            match unpack(word).cmp(&xy) {
                Equal => return Ok(true),
                Greater => return Ok(false),
                Less => {
                    self.remaining = tail;
                    self.skipped += 1;
                    if self.skipped % CHUNK == 0 {
                        #[cfg(test)]
                        before_skip_checkpoint(self.skipped);
                        observe(cancel, ErrorStage::CandidateValidation)?;
                    }
                }
            }
        }
        Ok(false)
    }
}

fn count_common<'a>(
    mut probes: &'a [u64],
    mut searched: &'a [u64],
    cancel: CancellationToken<'_>,
    #[cfg(test)] before_skip_checkpoint: &mut impl FnMut(usize),
) -> Result<u64> {
    if probes.len() > searched.len() {
        core::mem::swap(&mut probes, &mut searched);
    }
    let mut cursor = Membership::new(searched);
    let mut common = 0;
    for chunk in probes.chunks(CHUNK) {
        observe(cancel, ErrorStage::CandidateValidation)?;
        for &word in chunk {
            common += u64::from(cursor.includes(
                unpack(word),
                cancel,
                #[cfg(test)]
                before_skip_checkpoint,
            )?);
        }
    }
    Ok(common)
}

/// 从两个权威输入计算共同成员的基数，再按有限集合恒等式求期望基数。
/// 冻结候选严格递增且每项满足指定运算的成员公式时，得到候选是期望
/// 集合的子集。两者基数相同排除遗漏，足以确认精确结果，包括空集。
///
/// n、m 为输入长度，k 为冻结项数。两个独立判定共耗时 O(n+m+k)，
/// 只保留有限游标和坐标，辅助空间 O(1)，不分配和不调用 Producer。
pub(crate) fn verify(
    admission: &PointSetOperationAdmission<'_>,
    words: &[u64],
    #[cfg(test)] before_skip_checkpoint: &mut impl FnMut(usize),
) -> Result<()> {
    let cancel = admission.cancellation();
    let stage = ErrorStage::CandidateValidation;
    observe(cancel, stage)?;
    let [left, right] = admission.operands();
    let common = if left.shares_storage_with(right) {
        left.len()
    } else {
        count_common(
            left.words(),
            right.words(),
            cancel,
            #[cfg(test)]
            before_skip_checkpoint,
        )?
    };
    // 两份输入各至多 10M，交集基数不超过任一输入。先减再加。
    let only_left = left.len() - common;
    let only_right = right.len() - common;
    let expected = match admission.operation() {
        Union => left.len() + only_right,
        Intersection => common,
        Difference => only_left,
        SymmetricDifference => only_left + only_right,
    };
    let rejected = Error::new(ErrorCode::CandidateRejected);
    if count64(words.len())? != expected {
        return Err(rejected);
    }

    let mut a = Membership::new(left.words());
    let mut b = Membership::new(right.words());
    let mut previous = None;
    for chunk in words.chunks(CHUNK) {
        observe(cancel, stage)?;
        for &word in chunk {
            let xy = unpack(word);
            if previous.is_some_and(|last| last >= xy) {
                return Err(rejected);
            }
            let in_a = a.includes(
                xy,
                cancel,
                #[cfg(test)]
                before_skip_checkpoint,
            )?;
            let in_b = b.includes(
                xy,
                cancel,
                #[cfg(test)]
                before_skip_checkpoint,
            )?;
            let belongs = match admission.operation() {
                Union => in_a || in_b,
                Intersection => in_a && in_b,
                Difference => in_a && !in_b,
                SymmetricDifference => in_a != in_b,
            };
            if !belongs {
                return Err(rejected);
            }
            previous = Some(xy);
        }
    }
    observe(cancel, stage)
}
