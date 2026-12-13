//! 逐个原号反查完整性。以第一条为待证最小值上界，不依赖生成侧前缀状态。

use super::{ClearanceSupport, coordinate::Projection, distance::Feature, feet_check};
use crate::error::{observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{ClearanceFootKind, clearance_feet, clearance_nearest::decode};

/// @brief 按逆序核对每个原号与冻结结果的精确对应，并核实全部足点类别。
/// @pre 所有原目标已校验。投影与距离判号绑定同一位置。冻结载荷保持只读。
/// @post 拒绝非最小参照、漏项、伪并列、重复、乱序、错误类别和一切剩余项。
/// @complexity N 个目标至多 N−1 次距离比较，常数游标。取消或运算失败不发布。
pub(super) fn verify(
    targets: &[ClearanceSupport], words: &[u64], sign: &mut Projection<'_>,
    compare: impl FnMut(Feature, Feature) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<()> {
    verify_present(targets, words, sign, Some, compare, cancel)
}

/// 扩宽后的目标仅在零直径时没有支撑。参照和所有宣称并列的来源均必须非空。
pub(super) fn verify_present<T: Copy>(
    targets: &[T], words: &[u64], sign: &mut Projection<'_>,
    support: impl Fn(T) -> Option<ClearanceSupport>,
    mut compare: impl FnMut((T, ClearanceFootKind), (T, ClearanceFootKind)) -> Result<Ordering>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    require(words.len() <= targets.len())?;
    let (id, kind) = decode(*words.first().ok_or_else(rejected)?).ok_or_else(rejected)?;
    let reference = *targets.get(id as usize).ok_or_else(rejected)?;
    feet_check::verify(support(reference).ok_or_else(rejected)?, kind, sign)?;
    let mut remaining = words;
    for (i, &target) in targets.iter().enumerate().rev() {
        observe_at(cancel, stage)?;
        let claim = match remaining.last() {
            None => None,
            Some(&word) => {
                let (index, candidate) = decode(word).ok_or_else(rejected)?;
                require(index as usize <= i)?;
                (index as usize == i).then_some(candidate)
            }
        };
        let Some(geometry) = support(target) else {
            require(claim.is_none())?;
            continue;
        };
        // 未列项同样需要可靠类别，不能从缺席推出其距离严格更大。
        let current = match claim {
            Some(value) => value,
            None => clearance_feet::select(geometry, &mut *sign)?,
        };
        feet_check::verify(geometry, current, sign)?;
        let order = if i == id as usize {
            require(current == kind)?;
            Equal
        } else {
            compare((reference, kind), (target, current))?
        };
        require(order != Greater && (order == Equal) == claim.is_some())?;
        if claim.is_some() { remaining = remaining.split_last().ok_or_else(rejected)?.1; }
    }
    require(remaining.is_empty())
}
