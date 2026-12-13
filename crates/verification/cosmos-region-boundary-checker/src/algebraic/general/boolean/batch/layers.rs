//! 持有者身份只用于本次调用内合并别名。每个输入位置仍对面积贡献一次。
use super::{Geometry, Input, Fragments, filled, source};
use crate::error::{capacity_error, observe, rejected, require};
use core::ptr;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Group<'a> {
    pub input: Input<'a>,
    pub count: i64,
    pub end: usize,
}

fn key(input: Input<'_>) -> (u8, usize) {
    match input {
        Input::Legacy(r) => (0, ptr::from_ref(r).addr()),
        Input::Algebraic(r) => (1, ptr::from_ref(r).addr()),
    }
}

pub(super) fn group<'a, 'l>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, cancel: CancellationToken<'_>,
    ledger: &'l ResourceLedger,
) -> Result<super::Directory<'l, 'a>> {
    let n = inputs.len();
    let mut rows = BudgetedScratch::try_allocate(ledger, n)?;
    for (i, input) in inputs.clone().enumerate() {
        observe(cancel)?;
        rows.push((input, i))?;
    }
    require(rows.as_slice().len() == n)?;
    try_sort(rows.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok((key(a.0), a.1).cmp(&(key(b.0), b.1)))
    })?;
    let mut groups: BudgetedScratch<'_, Group<'_>> = BudgetedScratch::try_allocate(ledger, n)?;
    let mut roles = filled(ledger, n, usize::MAX, cancel)?;
    let mut end = 0usize;
    for &(input, pos) in rows.as_slice() {
        observe(cancel)?;
        if groups.as_slice().last().is_none_or(|last| key(last.input) != key(input)) {
            end = end.checked_add(input.len()).ok_or_else(capacity_error)?;
            groups.push(Group { input, count: 0, end })?;
        }
        let role = groups.as_slice().len() - 1;
        let weight = &mut groups.as_mut_slice()[role].count;
        *weight = weight.checked_add(1).ok_or_else(capacity_error)?;
        roles.as_mut_slice()[pos] = role;
    }
    drop(rows);
    verify_groups(inputs, groups.as_slice(), roles.as_slice(), ledger, cancel)
        .map_err(crate::error::cancel_at(cosmos_foundation::ErrorStage::CandidateValidation))?;
    Ok((groups, roles))
}

/// 按原序逐位置核验映射，指针相等才是同一个持有者。不得用几何相等代替身份。
pub(super) fn verify_groups<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>>, groups: &[Group<'_>], roles: &[usize],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut seen = filled(ledger, groups.len(), 0i64, cancel)?;
    let mut n = 0;
    require(inputs.len() == roles.len())?;
    for input in inputs {
        observe(cancel)?;
        let &role = roles.get(n).ok_or_else(rejected)?;
        let actual = groups.get(role).ok_or_else(rejected)?.input;
        require(match (input, actual) {
            (Input::Legacy(a), Input::Legacy(b)) => ptr::eq(a, b),
            (Input::Algebraic(a), Input::Algebraic(b)) => ptr::eq(a, b),
            _ => false,
        })?;
        let count = &mut seen.as_mut_slice()[role];
        *count = count.checked_add(1).ok_or_else(capacity_error)?;
        n += 1;
    }
    require(n == roles.len())?;
    let mut begin = 0;
    for (i, group) in groups.iter().enumerate() {
        observe(cancel)?;
        if i > 0 { require(key(groups[i - 1].input) < key(group.input))?; }
        require(group.count > 0 && group.count == seen.as_slice()[i])?;
        require(group.end.checked_sub(begin) == Some(group.input.len()))?;
        begin = group.end;
    }
    Ok(())
}

/// 以单调游标展平所有真实边。空组允许与前组有相同右端。
pub(super) fn stage<'l>(
    g: &mut Geometry<'l, '_>, groups: &[Group<'_>], ledger: &'l ResourceLedger,
) -> Result<Fragments<'l>> {
    let total = groups.last().map_or(0, |group| group.end);
    let (mut role, mut begin) = (0, 0);
    let (fragments, split) = source::stage_pair(g, [total, 0], ledger, |g, _, index| {
        while groups.get(role).is_some_and(|group| group.end <= index) {
            observe(g.eval.cancel)?;
            begin = groups[role].end;
            role += 1;
        }
        let input = groups.get(role).ok_or_else(rejected)?.input;
        source::read(g, input, index.checked_sub(begin).ok_or_else(rejected)?)
    })?;
    require(split == fragments.pieces.len())?;
    Ok(fragments)
}

/// 反查使用各组已核右端的二分定位，独立于构造时推进的组游标。
pub(super) fn bind(g: &mut Geometry<'_, '_>, f: &Fragments<'_>, groups: &[Group<'_>]) -> Result<()> {
    let total = groups.last().map_or(0, |group| group.end);
    source::verify_sequence(g, f, total, |index| {
        let role = groups.partition_point(|group| group.end <= index);
        let group = groups.get(role).ok_or_else(rejected)?;
        let local = group.input.len().checked_sub(group.end - index).ok_or_else(rejected)?;
        Ok((group.input, local))
    })
}
