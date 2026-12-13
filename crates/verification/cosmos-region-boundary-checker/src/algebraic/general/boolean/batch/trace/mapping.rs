//! 只为追溯结果建立角色到原输入位置的反向索引和每个单调片的真实方向。
use super::*;
use crate::algebraic::general::geometry::Geometry;
use core::cmp::Ordering;

pub(super) struct Mapping<'l> {
    pub offsets: BudgetedScratch<'l, usize>,
    pub positions: BudgetedScratch<'l, u32>,
    pub forward: BudgetedScratch<'l, bool>,
}

impl<'l> Mapping<'l> {
    /// 按已核重数建立各组尾偏移，从原输入最后一项开始逆填，恢复同组原位置的升序。
    pub(super) fn build(
        g: &mut Geometry<'_, '_>, f: &Fragments<'_>, groups: &[Group<'_>], roles: &[usize],
        ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        let cancel = g.eval.cancel;
        let n = groups.len().checked_add(1).ok_or_else(capacity_error)?;
        let mut offsets = BudgetedScratch::try_allocate(ledger, n)?;
        let mut end = 0usize;
        for group in groups {
            observe(cancel)?;
            let len = usize::try_from(group.count).map_err(|_| capacity_error())?;
            end = end.checked_add(len).ok_or_else(capacity_error)?;
            offsets.push(end)?;
        }
        require(end == roles.len())?;
        offsets.push(end)?;
        let mut positions = filled(ledger, end, u32::MAX, cancel)?;
        for (position, &role) in roles.iter().enumerate().rev() {
            observe(cancel)?;
            let target = &mut offsets.as_mut_slice()[role];
            *target = target.checked_sub(1).ok_or_else(rejected)?;
            positions.as_mut_slice()[*target] = small(position)?;
        }
        let mut forward = BudgetedScratch::try_allocate(ledger, f.pieces.len())?;
        for piece in f.pieces.as_slice() {
            observe(cancel)?;
            forward.push(g.cmp_point(piece.endpoints[0], piece.endpoints[1])? == Ordering::Less)?;
        }
        Ok(Self { offsets, positions, forward })
    }

    pub(super) fn positions(&self, role: usize) -> Result<&[u32]> {
        let &[start, end] = self.offsets.as_slice().get(role..).and_then(|s| s.first_chunk::<2>())
            .ok_or_else(rejected)?;
        self.positions.as_slice().get(start..end).ok_or_else(rejected)
    }

    /// @pre 原位置表已经按实际借用身份逐一检查，经过已通过完整嵌入核验。
    /// @post 各组内原位置严格递增，各组互斥且总数等于原长，故覆盖所有位置且不重复。
    /// 首原子按端点秩升序，低端等于片起点当且仅当片正向。与原弧顺逆时针无关。
    pub(super) fn verify(
        &self, g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>,
        groups: &[Group<'_>], roles: &[usize],
    ) -> Result<()> {
        let cancel = g.eval.cancel;
        let offsets = self.offsets.as_slice();
        require(offsets.len().checked_sub(1) == Some(groups.len()) && offsets[0] == 0)?;
        require(offsets[groups.len()] == roles.len() && self.positions.as_slice().len() == roles.len())?;
        for (role, group) in groups.iter().enumerate() {
            observe(cancel)?;
            let positions = self.positions(role)?;
            require(i64::try_from(positions.len()).ok() == Some(group.count))?;
            let mut last = None;
            for &position in positions {
                observe(cancel)?;
                require(last.is_none_or(|p| p < position) && roles.get(position as usize) == Some(&role))?;
                last = Some(position);
            }
        }
        let forward = self.forward.as_slice();
        require(forward.len() == f.pieces.len())?;
        let mut next = 0;
        for pass in a.occurrences.as_slice() {
            observe(cancel)?;
            if pass.fragment != next { continue; }
            let low = a.atoms.as_slice()[pass.atom].ends[0];
            let start = f.pieces.as_slice()[next].endpoints[0];
            let sense = g.cmp_point(start, a.vertices.as_slice()[low])?;
            require(forward[next] == (sense == Ordering::Equal))?;
            next += 1;
        }
        require(next == forward.len())
    }
}
