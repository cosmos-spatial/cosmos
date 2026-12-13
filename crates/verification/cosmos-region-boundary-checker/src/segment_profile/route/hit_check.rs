//! 独立记录两个存在命题的最早见证，不读候选归并槽或其局部最小值。

use super::hits_result::decode;
use crate::error::{observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

#[derive(Clone, Copy, Default)]
pub(super) struct Expected {
    below: Option<u32>,
    contact: Option<u32>,
}

impl Expected {
    /// 切点本身和后继开区间都可能是唯一证据，最后一行的空后继不可参与。
    pub fn record(&mut self, piece: u32, at: Ordering, after: Option<Ordering>) {
        if at == Less || after == Some(Less) {
            self.below = Some(self.below.map_or(piece, |old| old.min(piece)));
        }
        if at == Equal || after == Some(Equal) {
            self.contact = Some(self.contact.map_or(piece, |old| old.min(piece)));
        }
    }
}

/// @brief 对每个原号独立选择先验见证，严格低于优先于仅接触。
/// @pre expected 与目标一一对应，所有候选对已核销。只读同一冻结载荷。
/// @post 缺行、位置或关系错误、重复行及不完整尾字均拒绝。O(目标数) 时间，常数空间。
pub(super) fn frozen(expected: &[Expected], words: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    let mut index = 0;
    for (j, item) in expected.iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let (piece, relation) = match (item.below, item.contact) {
            (Some(i), _) => (i, Less),
            (None, Some(i)) => (i, Equal),
            (None, None) => continue,
        };
        let hit = decode(words, index).ok_or_else(rejected)?;
        require(usize::try_from(hit.target_index).ok() == Some(j))?;
        require(hit.piece_index == piece && hit.relation == relation)?;
        index += 1;
    }
    require(index.checked_mul(2) == Some(words.len()))
}
