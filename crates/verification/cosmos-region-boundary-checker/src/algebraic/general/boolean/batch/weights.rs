//! 仅在实际来源、连续经过和原子端点均已查验后累加层数跳变。
use super::{Arrangement, Fragments, Geometry, Group, filled};
use crate::error::{capacity_error, observe, rejected, require};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 按单调片实际行进方向为其每次经过贡献持有者的出现次数。
pub(super) fn jumps<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, groups: &[Group<'_>],
    ledger: &'l ResourceLedger,
) -> Result<BudgetedScratch<'l, i64>> {
    let cancel = g.eval.cancel;
    let mut delta = filled(ledger, a.atoms.len(), 0i64, cancel)?;
    let mut role = 0;
    let mut passes = a.occurrences.as_slice().iter().peekable();
    for (i, piece) in f.pieces.as_slice().iter().enumerate() {
        observe(cancel)?;
        while groups.get(role).is_some_and(|group| group.end <= piece.source) {
            observe(cancel)?;
            role += 1;
        }
        let weight = groups.get(role).ok_or_else(rejected)?.count;
        let signed = match g.cmp_point(piece.endpoints[0], piece.endpoints[1])? {
            Ordering::Less => weight,
            Ordering::Greater => -weight,
            Ordering::Equal => return Err(rejected()),
        };
        while let Some(pass) = passes.next_if(|pass| pass.fragment == i) {
            observe(cancel)?;
            let sum = &mut delta.as_mut_slice()[pass.atom];
            *sum = sum.checked_add(signed).ok_or_else(capacity_error)?;
        }
    }
    require(passes.next().is_none())?;
    Ok(delta)
}

/// @brief 从已检查的无权边差出发，沿真实原边块只补回别名多出的次数。
/// @pre embedding 已证明经过按片号、原子端点升序，且首原子低端就是本片低端。
/// 因此首原子低端恰为片起点当且仅当走向与原子相同。净零原子也必须参与。
/// @complexity 按组、源边、单调片、经过与原子线性处理，精确比较另计位长。
pub(super) fn verify(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, groups: &[Group<'_>],
    delta: &[i64], ledger: &ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    require(delta.len() == a.atoms.len())?;
    let mut actual = BudgetedScratch::try_allocate(ledger, delta.len())?;
    for atom in a.atoms.as_slice() {
        observe(cancel)?;
        actual.push(atom.delta)?;
    }
    let passes = a.occurrences.as_slice();
    let (mut block, mut next) = (0, 0);
    for group in groups {
        observe(cancel)?;
        let extra = group.count - 1;
        for _ in 0..group.input.len() {
            observe(cancel)?;
            let [begin, end] = f.blocks.as_slice()[block].range;
            block += 1;
            for i in begin..end {
                observe(cancel)?;
                let first = passes.get(next).filter(|p| p.fragment == i).ok_or_else(rejected)?;
                let sign = if extra == 0 { 0 } else {
                    let low = a.atoms.as_slice()[first.atom].ends[0];
                    let start = f.pieces.as_slice()[i].endpoints[0];
                    if g.cmp_point(start, a.vertices.as_slice()[low])? == Ordering::Equal { extra } else { -extra }
                };
                while let Some(pass) = passes.get(next).filter(|p| p.fragment == i) {
                    observe(cancel)?;
                    let sum = &mut actual.as_mut_slice()[pass.atom];
                    *sum = sum.checked_add(sign).ok_or_else(capacity_error)?;
                    next += 1;
                }
            }
        }
    }
    require(next == passes.len() && block == f.blocks.len())?;
    for (&claimed, &checked) in delta.iter().zip(actual.as_slice()) {
        observe(cancel)?;
        require(claimed == checked)?;
    }
    Ok(())
}
