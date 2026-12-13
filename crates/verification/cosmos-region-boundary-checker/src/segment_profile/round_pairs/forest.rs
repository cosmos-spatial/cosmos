//! 检查侧用成员环维护已证连通关系，不依赖候选的并查父链或最小号。

use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::RoundSupport;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
struct Member {
    owner: u32,
    next: u32,
    // 仅组号位置保存非零大小，该位置始终是本环的成员。
    size: u32,
}

pub(super) struct Forest<'l> {
    members: BudgetedScratch<'l, Member>,
    edges: BudgetedScratch<'l, [u32; 2]>,
    groups: usize,
}

pub(super) fn controls() -> u64 {
    size_of::<(
        [Result<Forest<'_>>; 4], [Result<BudgetedScratch<'_, Member>>; 3],
        [Result<BudgetedScratch<'_, [u32; 2]>>; 3], [Member; 16], [u32; 32], [usize; 42],
    )>() as u64
}

impl<'l> Forest<'l> {
    /// 为每个非空原号建立单点环。空项只占原号槽，不加入任何环。
    pub(super) fn new(
        input: &[RoundSupport], materials: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut members = BudgetedScratch::try_allocate(ledger, input.len())?;
        let mut groups = 0;
        for (index, item) in input.iter().enumerate() {
            observe_at(cancel, ErrorStage::CandidateValidation)?;
            let id = u32::try_from(index).map_err(|_| capacity_error())?;
            let present = item.diameter_nm > 0;
            let owner = if present { id } else { u32::MAX };
            groups += usize::from(present);
            members.push(Member { owner, next: id, size: u32::from(present) })?;
        }
        require(groups == materials)?;
        let edges = BudgetedScratch::try_allocate(ledger, materials.saturating_sub(1))?;
        Ok(Self { members, edges, groups })
    }

    pub(super) fn groups(&self) -> usize { self.groups }
    pub(super) fn edges(&self) -> &[[u32; 2]] { self.edges.as_slice() }

    fn member(&self, i: u32) -> Result<Member> {
        self.members.as_slice().get(i as usize).copied().ok_or_else(rejected)
    }

    fn owner(&self, i: u32) -> Result<u32> {
        let id = self.member(i)?.owner;
        let entry = self.member(id)?;
        require(entry.owner == id && entry.size != 0)?;
        Ok(id)
    }

    pub(super) fn separate(&self, [i, j]: [u32; 2]) -> Result<bool> {
        Ok(self.owner(i)? != self.owner(j)?)
    }

    /// @brief 只为刚通过原号核对的真实接触连边，合并两组且保留所有原号。
    /// @pre i<j，两个原号各自有效且异组。失败时调用者必须丢弃整份工作区。
    /// @post 两个不相交的成员环拼成一个环，原连通关系只增不减，新增一条无环边。
    /// @complexity 每项被改标时所在组至少翻倍，所有合并总时间 O(M log(M+1))。
    pub(super) fn connect(&mut self, [i, j]: [u32; 2], cancel: CancellationToken<'_>) -> Result<()> {
        let mut large = self.owner(i)?;
        let mut small = self.owner(j)?;
        require(i < j && large != small)?;
        if self.member(large)?.size < self.member(small)?.size {
            core::mem::swap(&mut large, &mut small);
        }
        let a = self.member(large)?;
        let b = self.member(small)?;
        let total = a.size.checked_add(b.size).ok_or_else(rejected)?;
        let at = self.edges().len();
        self.edges.push([i, j])?;
        require(self.edges().get(at) == Some(&[i, j]) && self.edges().len() == at + 1)?;

        // 每访问一个成员就改掉旧组号。同一位置被重复访问或跨到其他环都会失败。
        let mut k = small;
        for _ in 0..b.size {
            observe_at(cancel, ErrorStage::CandidateValidation)?;
            let cell = self.members.as_mut_slice().get_mut(k as usize).ok_or_else(rejected)?;
            require(cell.owner == small)?;
            cell.owner = large;
            k = cell.next;
        }
        require(k == small)?;
        // 保留两环内部的相邻关系，只交换两个组号的后继。
        let members = self.members.as_mut_slice();
        members[large as usize].next = b.next;
        members[large as usize].size = total;
        members[small as usize].next = a.next;
        members[small as usize].size = 0;
        self.groups = self.groups.checked_sub(1).ok_or_else(rejected)?;
        Ok(())
    }

    /// @brief 从已证分组反查候选。逐成员要求代表同组、整组唯一且不大于任一成员。
    /// @pre 候选已冻结，按原号的一致前缀后紧跟选中边。零直径和越界不得成为代表。
    /// @post 仅当最小号、原出现覆盖与见证森林全部一致时通过。O(N) 时间，O(1) 附加空间。
    pub(super) fn verify(
        &self, input: &[RoundSupport], words: &[u32], cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let (ids, edges) = words.split_at_checked(input.len()).ok_or_else(rejected)?;
        require(self.members.as_slice().len() == ids.len())?;
        require(self.edges().len().checked_mul(2) == Some(edges.len()))?;
        let mut materials = 0usize;
        let mut roots = 0;
        for (i, (&r, item)) in ids.iter().zip(input).enumerate() {
            observe_at(cancel, ErrorStage::CandidateValidation)?;
            let id = u32::try_from(i).map_err(|_| capacity_error())?;
            if item.diameter_nm == 0 {
                require(r == u32::MAX && self.member(id)?.owner == u32::MAX)?;
                continue;
            }
            materials += 1;
            let group = self.owner(id)?;
            require(r <= id && self.owner(r)? == group && ids.get(group as usize) == Some(&r))?;
            roots += usize::from(r == id);
        }
        require(roots == self.groups && self.edges().len().checked_add(roots) == Some(materials))?;
        for (pair, expected) in edges.chunks_exact(2).zip(self.edges()) {
            observe_at(cancel, ErrorStage::CandidateValidation)?;
            require(pair == expected)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceSupport;
    use cosmos_foundation::ErrorCode;
    use cosmos_pointset_checker::{Point, RawPoint32};

    fn disk(x: i32) -> RoundSupport {
        let p = Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
        RoundSupport { support: ClearanceSupport::Point(p), diameter_nm: 2 }
    }

    #[test]
    fn even_valid_edges_cannot_hide_nonminimal_or_mixed_labels() {
        let items = [disk(0), disk(2), disk(10), RoundSupport { diameter_nm: 0, ..disk(2) }];
        let ledger = ResourceLedger::new(0, 0, 65536, 65536).unwrap();
        let cancel = CancellationToken::empty();
        {
            let mut forest = Forest::new(&items, 3, &ledger, cancel).unwrap();
            forest.connect([0, 1], cancel).unwrap();
            let empty = u32::MAX;
            let check = |words: &[u32]| forest.verify(&items, words, cancel);
            check(&[0, 0, 2, empty, 0, 1]).unwrap();
            for bad in [
                &[1, 1, 2, empty, 0, 1][..], &[0, 1, 2, empty, 0, 1], &[0, 0, 0, empty, 0, 1],
                &[0, 0, 2, 3, 0, 1], &[0, 0, 2, empty, 0, 2], &[0, 0, 2, empty],
            ] {
                assert_eq!(check(bad).unwrap_err().code, ErrorCode::CandidateRejected);
            }
            assert_eq!(forest.connect([0, 1], cancel).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn an_incomplete_member_ring_cannot_skip_a_required_relabel() {
        let items = [disk(0); 4];
        let ledger = ResourceLedger::new(0, 0, 65536, 65536).unwrap();
        let cancel = CancellationToken::empty();
        {
            let mut forest = Forest::new(&items, 4, &ledger, cancel).unwrap();
            forest.connect([0, 1], cancel).unwrap();
            forest.connect([2, 3], cancel).unwrap();
            // 两个组均长二，强行让待迁移环提前回到起点。
            forest.members.as_mut_slice()[2].next = 2;
            let err = forest.connect([1, 3], cancel).unwrap_err();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
    }
}
