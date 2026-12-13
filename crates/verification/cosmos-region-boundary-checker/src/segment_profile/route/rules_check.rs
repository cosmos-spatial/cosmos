//! 规则标签以真实几何三态核对。已归并的局部表逐行回到原裕量图，接头要求两侧都通过。

use super::{RouteDomain, RouteMarginProfile, check, collect::Original};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::{ClearanceRule, blocks::Rows};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

/// “严格大于”和“符合本项规则”两位唯一确定三态。不能用归并结果反推真实几何状态。
pub(super) fn label(value: Ordering, rule: ClearanceRule, got: Ordering) -> Result<()> {
    let allowed = value == Greater || (value == Equal && rule == ClearanceRule::AtLeast);
    require((got == Greater) == (value == Greater) && (got != Less) == allowed)
}

/// @brief 对照同一原图和逐目标已验标签检查每个真段的位置、极大性与覆盖。
/// @pre 标签只改变开闭资格，未删除同位或被遮蔽的出现，局部原式由同一组输入产生。
/// @post 合并接头处，前片末行与后片首行各核对一次同一真值。周期末端回查首位。
/// @complexity 局部表 M 行，冻结表 R 段，O(M+R) 时间、常数游标。只读且不新建账目。
pub(super) fn frozen(
    profile: &RouteMarginProfile<'_>, rows: &Rows<'_, Original>, words: &[u64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let check_cancel = || observe_at(cancel, ErrorStage::CandidateValidation);
    let periodic = profile.domain == RouteDomain::Loop;
    let count = profile.len();
    let last = count.checked_sub(1).and_then(|n| n.checked_mul(2))
        .and_then(|n| n.checked_add(usize::from(periodic))).ok_or_else(capacity_error)?;
    require(words.len() % 2 == 0)?;
    let mut prior = None;
    for pair in words.chunks_exact(2) {
        check_cancel()?;
        require(pair[0] <= pair[1] && pair[1] <= last as u64)?;
        if let Some(end) = prior { require(pair[0] > end + 1)?; }
        prior = Some(pair[1]);
    }
    let mut pending = words;
    let mut verify = |id: usize, raw: Ordering, tagged: Ordering| {
        // 只有零裕量会因严格规则改变资格。最后一行的周期首位已越过游标。
        if raw != Equal { require(raw == tagged)?; }
        let included = if id == 0 {
            words.first() == Some(&0)
        } else {
            while !pending.is_empty() && pending[1] < id as u64 { pending = &pending[2..]; }
            !pending.is_empty() && pending[0] <= id as u64
        };
        require(included == (tagged != Less))
    };
    check::project(profile.pieces, profile.domain, rows, count, cancel, |i| profile.get(i),
        |index, k, row| {
            verify(2 * index, k.at(), row.at)?;
            if let Some(after) = row.after {
                verify(2 * index + 1, k.after().ok_or_else(rejected)?, after)?;
            }
            Ok(())
        })
}
