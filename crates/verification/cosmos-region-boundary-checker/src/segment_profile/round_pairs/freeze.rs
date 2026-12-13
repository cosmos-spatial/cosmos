//! 扫描时核对每条检查记录。扫描完毕后，按真实命中数冻结，再逐行比对最终读法。

use super::{RoundSupportClearance as Hit, RoundSupportContact as Contact, contact_result, result};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::blocks::Rows;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 两种关系使用相同的三字冻结布局，各自保留合法值域和对原号的要求。
pub(super) trait Record: Copy + Eq {
    fn encode(self) -> Result<[u32; 3]>;
    fn decode(words: &[u32]) -> Option<Self>;
}

impl Record for Hit {
    fn encode(self) -> Result<[u32; 3]> {
        let tag = match self.relation { Less => 0, Equal => 1, Greater => return Err(rejected()) };
        Ok([self.left_index, self.right_index, tag])
    }

    fn decode(words: &[u32]) -> Option<Self> { result::decode(words) }
}

impl Record for Contact {
    fn encode(self) -> Result<[u32; 3]> {
        use cosmos_region_boundary::RegionIntersectionDimension::{Area, Curve, Empty, Point};
        let tag = match self.dimension { Point => 0, Curve => 1, Area => 2, Empty => return Err(rejected()) };
        Ok([self.indices[0], self.indices[1], tag])
    }

    fn decode(words: &[u32]) -> Option<Self> { contact_result::decode(words) }
}

/// 每个通过闭盒核销的原号对恰调用一次。只追加已核实的小于和等于，不修改旧记录。
pub(super) fn record(rows: &mut Rows<'_, Hit>, ids: [u32; 2], relation: Ordering) -> Result<()> {
    if relation == Greater { return Ok(()); }
    push(rows, Hit { left_index: ids[0], right_index: ids[1], relation })
}

/// 记录已核实的关系，并用同一类型逐字段回读。出错时整批丢弃。
pub(super) fn push<T: Record>(rows: &mut Rows<'_, T>, value: T) -> Result<()> {
    let index = rows.len();
    rows.append(value)?;
    require(index.checked_add(1) == Some(rows.len()))?;
    require(rows.get(index)? == value)
}

/// @brief 每个真实来源对固定三个字。冻结顺序与检查记录一致，不要求在原输入上二次求距。
/// @pre 记录已经原位核对，扫描结束，所有暂存与结果均在同一账目。
/// @post 仅在最终载荷逐项核对成功后交付冻结所有者。时间和额外空间均为 O(K)。
pub(super) fn build<'l, T: Record>(
    rows: &Rows<'_, T>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u32, Frozen>> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let len = rows.len().checked_mul(3).ok_or_else(capacity_error)?;
    let layout = BufferLayout::for_capacity(u64::try_from(len).map_err(|_| capacity_error())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        for i in 0..rows.len() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            for word in rows.get(i)?.encode()? { loan.append(word)?; }
        }
    }
    let frozen = buffer.freeze(len).map_err(|(e, _)| e)?;
    verify(rows, frozen.as_slice(), cancel)?;
    Ok(frozen)
}

fn verify<T: Record>(rows: &Rows<'_, T>, words: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(rows.len().checked_mul(3) == Some(words.len()))?;
    for (i, data) in words.chunks_exact(3).enumerate() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        require(T::decode(data) == Some(rows.get(i)?))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::ErrorCode;

    #[test]
    fn reject_missing_swapped_or_invalid_final_records() {
        let ledger = ResourceLedger::new(0, 0, 65536, 65536).unwrap();
        {
            let mut rows = Rows::new(&ledger, 3);
            record(&mut rows, [1, 2], Less).unwrap();
            record(&mut rows, [1, 3], Greater).unwrap();
            record(&mut rows, [2, 1], Equal).unwrap();
            let check = |words: &[u32]| verify(&rows, words, CancellationToken::empty());
            check(&[1, 2, 0, 2, 1, 1]).unwrap();
            for wrong in [
                &[1, 2, 0][..], &[1, 2, 0, 1, 2, 1], &[1, 2, 0, 2, 1, 2],
                &[1, 2, 0, 2, 1, 0], &[1, 2, 0, 2, 1, 1, 0],
            ] {
                assert_eq!(check(wrong).unwrap_err().code, ErrorCode::CandidateRejected);
            }
        }
        ledger.seal().unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    }

    #[test]
    fn contact_rows_reject_reversed_indices_wrong_dimension_or_omission() {
        use cosmos_region_boundary::RegionIntersectionDimension::{Area, Curve};
        let ledger = ResourceLedger::new(0, 0, 65536, 65536).unwrap();
        {
            let mut rows = Rows::new(&ledger, 2);
            push(&mut rows, Contact { indices: [0, 1], dimension: Curve }).unwrap();
            push(&mut rows, Contact { indices: [1, 3], dimension: Area }).unwrap();
            let check = |data: &[u32]| verify(&rows, data, CancellationToken::empty());
            check(&[0, 1, 1, 1, 3, 2]).unwrap();
            for wrong in [
                &[0, 1, 1][..], &[0, 1, 1, 3, 1, 2], &[0, 1, 2, 1, 3, 2], &[0, 1, 1, 1, 3, 3],
            ] {
                assert_eq!(check(wrong).unwrap_err().code, ErrorCode::CandidateRejected);
            }
        }
        ledger.seal().unwrap();
    }
}
