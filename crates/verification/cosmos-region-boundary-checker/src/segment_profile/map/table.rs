//! 批内共享首末参数，逐来源只保留两端状态和实际内部行。
//! 暂存块是独占所有者。数组中的每块都在归还存储后退账，无嵌套析构元素。

use super::path::{Batch, Row};
use crate::error::{capacity_error, rejected, require};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_region_boundary::clearance_map::Id;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

use super::super::blocks::Rows;
#[cfg(test)]
use super::super::blocks::FIRST;

pub(super) struct Summary {
    begin: usize,
    len: u8,
    first: Ordering,
    right: Ordering,
    last: Ordering,
}

pub(super) struct Profiles<'l, S: Batch> {
    ends: [S::Parameter; 2],
    summaries: BudgetedScratch<'l, Summary>,
    rows: Rows<'l, Row<S::Parameter>>,
}

impl<'l, S: Batch> Profiles<'l, S> {
    pub(super) fn new(
        ends: [S::Parameter; 2], count: usize, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        let per_target = S::MAX_KNOTS.checked_sub(2).ok_or_else(rejected)?;
        let limit = count.checked_mul(per_target).ok_or_else(capacity_error)?;
        Ok(Self {
            ends, summaries: BudgetedScratch::try_allocate(ledger, count)?,
            rows: Rows::new(ledger, limit),
        })
    }

    pub(super) fn len(&self) -> usize { self.summaries.as_slice().len() }

    pub(super) fn interior(&self) -> usize { self.rows.len() }

    pub(super) fn end(&self, i: usize) -> Result<S::Parameter> {
        self.ends.get(i).copied().ok_or_else(rejected)
    }

    pub(super) fn length(&self, i: usize) -> Result<u8> {
        Ok(self.summaries.as_slice().get(i).ok_or_else(rejected)?.len)
    }

    /// @brief 追加一份已验单对并按原目标位置回读。失败后整表退出，不交付已写前缀。
    /// @pre 按原切片编号顺序独占追加，单对在回读结束前保持不变。
    /// @post 参数编码、点值、后继和单对逐项一致。后续追加不改已验前缀。
    /// @complexity 每目标 O(L) 时间，L 为局部切点数。除摘要外只增加 L−2 行。
    pub(super) fn push(&mut self, target: u32, profile: &S::Profile) -> Result<()> {
        require(target as usize == self.len())?;
        let n = S::length(profile);
        require((2..=S::MAX_KNOTS).contains(&n))?;
        let len = u8::try_from(n).map_err(|_| capacity_error())?;
        let first = S::knot(profile, 0)?;
        let last = S::knot(profile, n - 1)?;
        let begin = self.rows.len();
        for i in 1..n - 1 { self.rows.append(S::knot(profile, i)?)?; }
        self.summaries.push(Summary {
            begin, len, first: first.at, right: first.after.ok_or_else(rejected)?, last: last.at,
        })?;
        self.verify(target, profile)
    }

    fn verify(&self, target: u32, profile: &S::Profile) -> Result<()> {
        let len = self.length(target as usize)?;
        require(usize::from(len) == S::length(profile))?;
        for local in 0..len {
            let expected = S::knot(profile, usize::from(local))?;
            let actual = self.knot(Id { target, local })?;
            require(S::same(expected.parameter, actual.parameter))?;
            require(expected.at == actual.at && expected.after == actual.after)?;
            require(actual.after.is_some() == (local + 1 < len))?;
        }
        Ok(())
    }

    /// 只寻址已初始化的本来源切点。末点与首点可同位，仍按不同的行程参数读取。
    pub(super) fn knot(&self, id: Id) -> Result<Row<S::Parameter>> {
        let s = self.summaries.as_slice().get(id.target as usize).ok_or_else(rejected)?;
        require(id.local < s.len)?;
        if id.local == 0 {
            return Ok(Row { parameter: self.ends[0], at: s.first, after: Some(s.right) });
        }
        if id.local + 1 == s.len {
            return Ok(Row { parameter: self.ends[1], at: s.last, after: None });
        }
        let j = s.begin.checked_add(usize::from(id.local - 1)).ok_or_else(rejected)?;
        self.rows.get(j)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceParameter, entry};
    use core::cmp::Ordering::{Equal, Greater};
    use cosmos_foundation::{CancellationToken, ErrorCode};
    use cosmos_memory::typed_scratch_allocation_bytes;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_region_boundary::segment_profile::{Parameter, Query};
    use cosmos_support_checker::DirectedFragment;

    fn query() -> Query {
        let path = [0, 8].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let fragment = DirectedFragment::Segment { start: [4, -1], end: [4, 1] };
        Query::new(path, fragment, 2).unwrap()
    }

    fn ends() -> [ClearanceParameter; 2] {
        [0, 1].map(|n| ClearanceParameter(Parameter::ratio(n, 1)))
    }

    #[test]
    fn reject_changed_endpoint_state_or_interior_encoding_on_readback() {
        let book = ResourceLedger::new(0, 0, 1_000_000, 1_000_000).unwrap();
        let cancel = CancellationToken::empty();
        entry::with_workspace(&book, cancel, |work| {
            let one = entry::checked_profile(query(), work, cancel)?;
            let mut table = Profiles::<[Point; 2]>::new(ends(), 3, &book)?;
            for i in 0..3 { table.push(i, &one)?; }
            assert_eq!(table.interior(), 6);
            table.summaries.as_mut_slice()[1].right = Equal;
            assert_eq!(table.verify(1, &one).unwrap_err().code, ErrorCode::CandidateRejected);
            table.summaries.as_mut_slice()[1].right = Greater;
            // 原本的 1/4 与 3/4 不可交换。第二块的第一个位置属于最后一个来源。
            let rows = table.rows.test_block(1);
            rows[0].parameter = rows[1].parameter;
            assert_eq!(table.verify(2, &one).unwrap_err().code, ErrorCode::CandidateRejected);
            table.verify(0, &one)?;
            table.verify(1, &one)
        }).unwrap();
        book.seal().unwrap();
    }

    #[test]
    fn next_block_budget_failure_releases_prior_blocks_and_summary() {
        let work_book = ResourceLedger::new(0, 0, 1_000_000, 1_000_000).unwrap();
        let cancel = CancellationToken::empty();
        let one = entry::with_workspace(&work_book, cancel,
            |work| entry::checked_profile(query(), work, cancel)).unwrap();
        work_book.seal().unwrap();
        let bytes = typed_scratch_allocation_bytes::<Summary>(3).unwrap()
            + typed_scratch_allocation_bytes::<Row<ClearanceParameter>>(FIRST).unwrap();
        let book = ResourceLedger::new(0, 0, bytes, bytes).unwrap();
        {
            let mut table = Profiles::<[Point; 2]>::new(ends(), 3, &book).unwrap();
            for i in 0..2 { table.push(i, &one).unwrap(); }
            assert_eq!(book.snapshot().used, bytes);
            let err = table.push(2, &one).unwrap_err();
            assert_eq!(err.code, ErrorCode::BudgetExceeded);
            assert_eq!(book.snapshot().used, bytes);
        }
        book.seal().unwrap();
        assert_eq!((book.snapshot().used, book.snapshot().pending), (0, 0));
    }
}
