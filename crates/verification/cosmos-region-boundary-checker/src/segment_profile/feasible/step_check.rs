//! 由非空原区间的覆盖和总步号数独立核验冻结表，不重复生成侧的相邻合并。

use super::step_result::unpack;
use crate::error::{capacity_error, observe_at, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

fn add(count: u64, a: u32, b: u32) -> Result<u64> {
    require(a <= b)?;
    count.checked_add(u64::from(b)-u64::from(a)+1).ok_or_else(capacity_error)
}

/// @brief 核验全部格点且仅这些格点出现一次，所有区间均最大。
/// @pre 每个原分量已独立验过首尾成员和相邻排除，pieces 是其非空部分，按原序给定。
/// @post 冻结表须包含所有原步号，彼此不接触，基数相同。返回总数，错误或取消不签发。
/// @complexity 两个单调游标，O(R+K) 时间，O(1) 空间，q 取满 u32 不增加存储。
pub(super) fn verify(
    pieces: &[[u32; 2]], words: &[u64], q: u32, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    let mut actual = 0;
    let mut previous = None;
    for &word in words {
        observe_at(cancel, stage)?;
        let [a,b] = unpack(word);
        require(b <= q)?;
        if let Some(last) = previous { require(u64::from(a) > u64::from(last)+1)?; }
        actual = add(actual,a,b)?;
        previous = Some(b);
    }
    let mut expected = 0;
    let mut last = None;
    let mut i = 0;
    for &[a,b] in pieces {
        observe_at(cancel, stage)?;
        require(b <= q && last.is_none_or(|end| a > end))?;
        expected = add(expected,a,b)?;
        last = Some(b);
        loop {
            observe_at(cancel, stage)?;
            let [left,right] = unpack(*words.get(i).ok_or_else(rejected)?);
            if right >= a {
                require(left <= a && b <= right)?;
                break;
            }
            i += 1;
        }
    }
    require(actual == expected)?;
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::ErrorCode;

    #[test]
    fn cardinality_alone_cannot_certify_a_shift_and_coverage_cannot_certify_an_added_step() {
        let pieces = [[0,0],[1,1],[4,5]];
        let word = |a: u32, b: u32| (u64::from(a)<<32) | u64::from(b);
        let check = |words: &[u64]| verify(&pieces,words,5,CancellationToken::empty());
        assert_eq!(check(&[word(0,1),word(4,5)]).unwrap(),4);
        for bad in [
            &[][..], &[word(0,5)], &[word(0,1),word(3,4)], &[word(1,2),word(4,5)],
            &[word(0,0),word(1,1),word(4,5)], &[word(0,1),word(0,1),word(4,5)],
            &[word(0,1),word(4,6)], &[word(0,1),word(5,4)],
        ] {
            assert_eq!(check(bad).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }
}
