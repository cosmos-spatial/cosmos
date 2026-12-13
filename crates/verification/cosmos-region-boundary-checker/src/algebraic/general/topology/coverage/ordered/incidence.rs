//! 两组反向目录都先按原次序建表，再从实际桶头逐记录反查原始资料。
use super::{Arrangement, Fragments, NONE, filled};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Incidence<'l> {
    atoms: BudgetedScratch<'l, usize>,
    // 下标就是原始经过号。按同原子倒序链接，存放持有者号与前次经过。
    passes: BudgetedScratch<'l, [usize; 2]>,
    owners: BudgetedScratch<'l, usize>,
    positions: BudgetedScratch<'l, usize>,
}

impl<'l> Incidence<'l> {
    /// @pre 经过按单调片号排列，来源号按已绑定原边顺序排列，空组允许重复右界。
    /// @complexity 位置、组、原子、实际经过的线性时间和空间。原子不展开别名表。
    pub(super) fn build(
        f: &Fragments<'_>, a: &Arrangement<'_>, ends: &[usize], roles: &[usize],
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut owners = filled(ledger, ends.len(), NONE, cancel)?;
        let mut positions = BudgetedScratch::try_allocate(ledger, roles.len())?;
        for (pos, &role) in roles.iter().enumerate() {
            observe(cancel)?;
            let first = owners.as_mut_slice().get_mut(role).ok_or_else(rejected)?;
            positions.push(*first)?;
            *first = pos;
        }
        let mut atoms = filled(ledger, a.atoms.len(), NONE, cancel)?;
        let mut passes = BudgetedScratch::try_allocate(ledger, a.occurrences.len())?;
        let mut group = 0;
        for (id, pass) in a.occurrences.as_slice().iter().enumerate() {
            observe(cancel)?;
            let source = f.pieces.as_slice()[pass.fragment].source;
            while ends.get(group).is_some_and(|&end| end <= source) {
                observe(cancel)?;
                group += 1;
            }
            require(group < ends.len())?;
            let first = &mut atoms.as_mut_slice()[pass.atom];
            passes.push([group, *first])?;
            *first = id;
        }
        Ok(Self { atoms, passes, owners, positions })
    }

    /// @brief 严格递减号排除重访。每份记录的唯一实际归属与总数排除错桶或漏项。
    /// @pre 原边展平顺序与经过已核。单个规范区域的正长原子至多来自一个真边。
    /// @post 相反来源的经过也各自列入，正长无重叠由同一桶的组号严格递减复核。
    pub(super) fn verify(
        &self, f: &Fragments<'_>, a: &Arrangement<'_>, ends: &[usize], roles: &[usize],
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let positions = self.positions.as_slice();
        let passes = self.passes.as_slice();
        require(positions.len() == roles.len() && self.owners.as_slice().len() == ends.len())?;
        require(passes.len() == a.occurrences.len() && self.atoms.as_slice().len() == a.atoms.len())?;
        let mut used = 0usize;
        for (owner, &head) in self.owners.as_slice().iter().enumerate() {
            observe(cancel)?;
            require(head != NONE)?;
            let (mut at, mut prior) = (head, roles.len());
            while at != NONE {
                observe(cancel)?;
                require(at < prior && roles[at] == owner)?;
                used = used.checked_add(1).ok_or_else(capacity_error)?;
                prior = at;
                at = positions[at];
            }
        }
        require(used == roles.len())?;
        let mut count = 0usize;
        for (atom, &head) in self.atoms.as_slice().iter().enumerate() {
            observe(cancel)?;
            require(head != NONE)?;
            let (mut at, mut prior, mut owner) = (head, passes.len(), ends.len());
            while at != NONE {
                observe(cancel)?;
                require(at < prior)?;
                let pass = a.occurrences.as_slice()[at];
                let [group, next] = passes[at];
                require(pass.atom == atom && group < owner)?;
                let source = f.pieces.as_slice()[pass.fragment].source;
                require(source < ends[group] && (group == 0 || source >= ends[group - 1]))?;
                count = count.checked_add(1).ok_or_else(capacity_error)?;
                (prior, at, owner) = (at, next, group);
            }
        }
        require(count == passes.len())
    }

    /// 在已核验目录上跨一条边。原子净边差即使为零也不能省去分别翻转。
    pub(super) fn cross(
        &self, atom: usize, cancel: CancellationToken<'_>, mut flip: impl FnMut(usize) -> Result<()>,
    ) -> Result<()> {
        let mut pass = self.atoms.as_slice()[atom];
        while pass != NONE {
            observe(cancel)?;
            let [owner, next] = self.passes.as_slice()[pass];
            let mut pos = self.owners.as_slice()[owner];
            while pos != NONE {
                observe(cancel)?;
                flip(pos)?;
                pos = self.positions.as_slice()[pos];
            }
            pass = next;
        }
        Ok(())
    }
}
