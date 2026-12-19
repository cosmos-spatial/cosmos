//! 先以独立活动端点计数核定应有交盒对数，再绑定枚举出的原号和指定对。
use super::{Object, SceneRequirement as Test, SceneRule, Source, error, word};
use crate::algebraic::general::{buffer::filled, metric::Arena};
use crate::error::{capacity_error, observe, rejected, require};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_region_boundary::scene::{self, Bounds, Orders};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Plan<'l> {
    entries: BudgetedScratch<'l, [u32; 2]>,
    len: usize,
    rules: BudgetedScratch<'l, u32>,
    pub(super) candidates: u64,
}

fn key(rule: SceneRule) -> Option<[u32; 2]> {
    let [a, b] = rule.pair?;
    Some(if a < b { [a, b] } else { [b, a] })
}

impl Plan<'_> {
    pub(super) fn pairs(&self) -> &[[u32; 2]] { &self.entries.as_slice()[..self.len] }

    pub(super) fn scopes(&self, rules: &[SceneRule], pair: [u32; 2]) -> (&[u32], &[u32]) {
        let ids = self.rules.as_slice();
        let all = ids.partition_point(|&i| rules[i as usize].pair.is_none());
        let start = ids.partition_point(|&i| key(rules[i as usize]) < Some(pair));
        let end = ids.partition_point(|&i| key(rules[i as usize]) <= Some(pair));
        (&ids[..all], &ids[start..end])
    }
}

pub(super) fn controls() -> u64 {
    size_of::<(
        [Plan<'_>; 4], [Orders<'_>; 3], [BudgetedScratch<'_, Bounds>; 4],
        [BudgetedScratch<'_, usize>; 12], [BudgetedScratch<'_, [u64; 2]>; 3],
        [BudgetedScratch<'_, u32>; 12], [BudgetedScratch<'_, [u32; 2]>; 4],
        [Bounds; 10], [i128; 24], [usize; 112], [u64; 24],
    )>() as u64
}

/// 校验业务身份、指定方向及限值作用域。余量只约束指定对象对，不扩大公共搜索范围。
fn validate(
    input: &[Object<'_>], rules: &[SceneRule], radius: u64, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut ids = BudgetedScratch::try_allocate(ledger, input.len())?;
    for &(id, _) in input { observe(cancel)?; ids.push(id)?; }
    try_sort(ids.as_mut_slice(), |a, b| { observe(cancel)?; Ok(a.cmp(b)) })?;
    for pair in ids.as_slice().windows(2) {
        observe(cancel)?;
        if pair[0] == pair[1] { return Err(error()); }
    }
    let mut reach = radius;
    for rule in rules {
        observe(cancel)?;
        if let Some([i, j]) = rule.pair {
            if i == j || i.max(j) as usize >= input.len() { return Err(error()); }
        } else {
            match rule.requirement {
                Test::Covers(_) | Test::ContainsInInterior => return Err(error()),
                Test::Clearance(limit) => reach = reach.max(limit),
                _ => {}
            }
        }
    }
    Ok(reach)
}

/// 从实际边反向复查外包。有效轴必须覆盖每片的保守界，未知轴必须覆盖完整可编码范围。
fn enclosure(
    src: Source<'_>, count: usize, reach: u64, w: &mut Arena<'_, '_>,
) -> Result<Bounds> {
    let base = w.mark();
    let cancel = w.cancel;
    let proposal = scene::enclosing(count, reach, cancel, |i| {
        w.trim(base);
        src.read(i, w)?.bounds(w)
    })?;
    for i in (0..count).rev() {
        observe(cancel)?;
        w.trim(base);
        let edge = src.read(i, w)?.bounds(w)?;
        for ([lo, hi], axis) in proposal.into_iter().zip(edge) {
            let [a, b] = axis.unwrap_or([i64::MIN, i64::MAX]);
            require(a <= b && lo <= i128::from(a)
                && hi - i128::from(b) >= i128::from(reach) * 16_777_216)?;
        }
    }
    w.trim(base);
    Ok(proposal)
}

fn expected(
    boxes: &[Bounds], orders: &Orders<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let (x, y, ranks) = orders.axes();
    let count = boxes.len().checked_mul(2).ok_or_else(capacity_error)?;
    require(x.len() == count && y.len() == count && ranks.len() == count)?;
    for (axis, events) in [x, y].into_iter().enumerate() {
        let mut last = None;
        for (j, &end) in events.iter().enumerate() {
            observe(cancel)?;
            let bounds = boxes.get(end / 2).ok_or_else(rejected)?;
            let next = (bounds[axis][end % 2], end % 2, end / 2);
            require(last.is_none_or(|old| old < next))?;
            if axis == 1 { require(ranks[end] == j + 1)?; }
            last = Some(next);
        }
    }
    let expected = crate::disk_contacts::count::counts(x, ranks, ledger, cancel)?;
    expected.as_slice().iter().try_fold(0u64, |n, &delta| {
        observe(cancel)?;
        n.checked_add(delta).ok_or_else(capacity_error)
    })
}

fn check_pairs(
    plan: &Plan<'_>, boxes: &[Bounds], map: &[usize], rules: &[SceneRule], cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut previous = None;
    let mut actual = 0u64;
    for &pair @ [i, j] in plan.pairs() {
        observe(cancel)?;
        require(i < j && (j as usize) < map.len() && previous.is_none_or(|p| p < pair))?;
        previous = Some(pair);
        let [a, b] = pair.map(|id| boxes.get(map[id as usize]));
        if let (Some(a), Some(b)) = (a, b)
            && (0..2).all(|k| a[k][0] <= b[k][1] && b[k][0] <= a[k][1]) {
            actual = actual.checked_add(1).ok_or_else(capacity_error)?;
        } else {
            require(!plan.scopes(rules, pair).1.is_empty())?;
        }
    }
    require(actual == plan.candidates)?;
    for &rule in rules {
        observe(cancel)?;
        if let Some(pair) = key(rule) { require(plan.pairs().binary_search(&pair).is_ok())?; }
    }
    Ok(())
}

/// @brief 只展开同批非空材料的两轴相交闭盒及指定对。索引只供本次调用消费。
/// @post 有序行无重无漏，规则按无序对分组，每组按原号排列。未知轴只影响效率。
/// @complexity 常规排序 O((N+B+Q) log(N+B+Q+2))，另计逐片读数。暂存 O(N+B+Q)。
pub(super) fn build<'l>(
    input: &[Object<'_>], rules: &[SceneRule], radius: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Plan<'l>> {
    let reach = validate(input, rules, radius, ledger, cancel)?;
    let index = scene::index_rules(rules, ledger, cancel)?;
    require(index.as_slice().len() == rules.len())?;
    let mut last = None;
    for &id in index.as_slice() {
        observe(cancel)?;
        let next = (key(*rules.get(id as usize).ok_or_else(rejected)?), id);
        require(last.is_none_or(|old| old < next))?;
        last = Some(next);
    }
    let mut boxes = BudgetedScratch::try_allocate(ledger, input.len())?;
    let mut active = BudgetedScratch::try_allocate(ledger, input.len())?;
    let mut map = filled(ledger, input.len(), usize::MAX, cancel)?;
    {
        let mut w = Arena::new(ledger, cancel)?;
        for (i, &(_, object)) in input.iter().enumerate() {
            observe(cancel)?;
            let src = Source::Boundary(object);
            let count = src.count()?;
            if count == 0 { continue; }
            map.as_mut_slice()[i] = boxes.as_slice().len();
            boxes.push(enclosure(src, count, reach, &mut w)?)?;
            active.push(word(i)?)?;
        }
    }
    let boxes = boxes.as_slice();
    let orders = Orders::build(boxes, ledger, cancel)?;
    let candidates = expected(boxes, &orders, ledger, cancel)?;
    let cap = usize::try_from(candidates).ok().and_then(|n| n.checked_add(rules.len()))
        .ok_or_else(capacity_error)?;
    let mut entries = BudgetedScratch::try_allocate(ledger, cap)?;
    let hits = orders.visit(ledger, cancel, |[a, b]| {
        let at = |i: usize| active.as_slice().get(i).copied().ok_or_else(rejected);
        entries.push([at(a)?, at(b)?])
    })?;
    require(hits as u64 == candidates)?;
    for &rule in rules {
        observe(cancel)?;
        if let Some(pair) = key(rule) { entries.push(pair)?; }
    }
    let len = scene::sort_pairs(entries.as_mut_slice(), cancel)?;
    require(len <= entries.as_slice().len())?;
    let plan = Plan { entries, len, candidates, rules: index };
    check_pairs(&plan, boxes, map.as_slice(), rules, cancel)?;
    Ok(plan)
}
