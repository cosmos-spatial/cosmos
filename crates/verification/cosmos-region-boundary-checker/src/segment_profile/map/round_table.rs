//! 将逐原号的检查记录压成命中表。先验证每个标记，再从尾至头核对只读载荷。

use super::ClearanceFootKind;
use crate::error::{capacity_error, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_region_boundary::clearance_nearest::{kind_code, read_kind};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

type Hit = (Ordering, ClearanceFootKind);

/// 0 专指未命中。每个原号只追加一次，后续操作不能写回先前位置。
pub(super) fn record(
    marks: &mut BudgetedScratch<'_, u8>, index: usize, hit: Option<Hit>,
) -> Result<()> {
    require(marks.as_slice().len() == index)?;
    let byte = match hit {
        None => 0,
        Some((Less, kind)) => (kind_code(kind) << 2) | 1,
        Some((Equal, kind)) => (kind_code(kind) << 2) | 2,
        Some((Greater, _)) => return Err(rejected()),
    };
    marks.push(byte)?;
    let stored = *marks.as_slice().get(index).ok_or_else(rejected)?;
    require(read(stored)? == hit)
}

fn read(byte: u8) -> Result<Option<Hit>> {
    if byte == 0 { return Ok(None); }
    let kind = read_kind(byte >> 2).ok_or_else(rejected)?;
    match byte & 3 {
        1 => Ok(Some((Less, kind))),
        2 => Ok(Some((Equal, kind))),
        _ => Err(rejected()),
    }
}

/// 低 32 位为原号，第 32 位区分严格小于和等于。余下位必须完整解为合法类别。
pub(super) fn decode(word: u64) -> Option<(u32, Ordering, ClearanceFootKind)> {
    let kind = read_kind(u8::try_from(word >> 33).ok()?)?;
    let relation = if word & (1 << 32) == 0 { Less } else { Equal };
    Some(((word & u64::from(u32::MAX)) as u32, relation, kind))
}

/// @brief 按原号写出命中，逐原号反向核对冻结内容，不依赖写入游标或命中数保证完整。
/// @pre marks 已按输入逐项记录，count 仅用于本次受控申请。同步持有，不保留暂存借用。
/// @post 缺项、多项、错序、错类或取消均失败。O(M) 时间，载荷 K 个 u64。
pub(super) fn freeze<'l>(
    marks: &[u8], count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    require(count <= marks.len())?;
    let layout = BufferLayout::for_capacity(u64::try_from(count).map_err(|_| capacity_error())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        for (i, &mark) in marks.iter().enumerate() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            if mark == 0 { continue; }
            let id = u32::try_from(i).map_err(|_| capacity_error())?;
            let kind = u64::from(mark >> 2);
            let equal = u64::from((mark & 3) == 2);
            loan.append((kind << 33) | (equal << 32) | u64::from(id))?;
        }
    }
    let frozen = buffer.freeze(count).map_err(|(e, _)| e)?;
    verify(marks, frozen.as_slice(), cancel)?;
    Ok(frozen)
}

fn verify(marks: &[u8], mut words: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    for (i, &mark) in marks.iter().enumerate().rev() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if let Some((order, kind)) = read(mark)? {
            let (&word, rest) = words.split_last().ok_or_else(rejected)?;
            let (id, actual, feature) = decode(word).ok_or_else(rejected)?;
            require(id as usize == i && actual == order && feature == kind)?;
            words = rest;
        }
    }
    require(words.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::ErrorCode;

    #[test]
    fn missing_repeated_reordered_and_forged_records_are_rejected() {
        // 编号 1 是点上的严格小于，编号 3 是圆心整族等于。其余目标未命中。
        let marks = [0, 1, 0, 26, 0];
        let cancel = CancellationToken::empty();
        let a = 1;
        let b = (6 << 33) | (1 << 32) | 3;
        verify(&marks, &[a, b], cancel).unwrap();
        for bad in [
            &[][..], &[a], &[b], &[b, a], &[a, a, b], &[a, 2, b], &[a, b, b],
            &[0, b], &[a, b ^ (1 << 32)], &[a, b ^ (2 << 33)], &[a, b | (1 << 55)],
        ] {
            assert_eq!(verify(&marks, bad, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        for invalid in [3, 4, 29, 255] {
            assert_eq!(verify(&[invalid], &[0], cancel).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }
}
