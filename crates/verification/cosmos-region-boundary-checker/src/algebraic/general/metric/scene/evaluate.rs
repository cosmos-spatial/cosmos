//! 将本次两份闭材料上的九格、达值点对和规则冲突绑定在相同的有序行。
use super::{Input, Object, SceneRequirement as Test, SceneRule, Source, plan::Plan, word};
use super::super::{Arena, Scalar, storage::Layout};
use crate::algebraic::general::{boolean::relation, buffer::Buffer, nearest::DistanceSource};
use crate::error::{observe, require};
use crate::{RegionPointLocation as Location, RegionRelation};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::{RegionIntersectionDimension as D, scene::{self, Facts}};
use cosmos_runtime::{PreparedResult, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub(super) pair: [u32; 2],
    pub(super) matrix: RegionRelation,
    pub(super) order: Option<Ordering>,
    pub(super) hits: [u32; 2],
    pub(super) proof: [u32; 3],
}

pub(super) struct Table<'l> {
    pub(super) rows: Buffer<'l, Row>,
    pub(super) conflicts: Buffer<'l, u32>,
    pub(super) witnesses: Buffer<'l, u32>,
}

fn material(input: Input<'_>) -> Source<'_> {
    match input {
        Input::Legacy(r) => Source::Ordinary(DistanceSource::Region(r)),
        Input::Algebraic(r) => Source::Region(r),
    }
}

/// 距离沿用原始双树、实际包含判定和达值核对。保留暂存的冻结字，不在内层提交。
fn witness<'l>(
    inputs: [Source<'_>; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PreparedResult<'l, u32>>> {
    let counts = [inputs[0].count()?, inputs[1].count()?];
    if counts.contains(&0) { return Ok(None); }
    super::super::prepare(inputs, counts, ledger, cancel).map(Some)
}

fn import(w: &mut Arena<'_, '_>, pending: &Option<PreparedResult<'_, u32>>) -> Result<Option<Scalar>> {
    pending.as_ref().map(|data| {
        let parsed = Layout::<10>::read(data.as_slice())?;
        parsed.import(w, [parsed.ids[0], parsed.ids[1]])
    }).transpose()
}

fn compare(w: &mut Arena<'_, '_>, distance: Option<Scalar>, nm: u64) -> Result<Option<Ordering>> {
    let Some(squared) = distance else { return Ok(None); };
    let start = w.mark();
    let limit = u128::from(nm) * u128::from(nm);
    let rhs = Scalar([w.integer_parts(limit, IntegerSign::Positive)?, 1]);
    let order = squared.compare(w, rhs)?;
    w.trim(start);
    Ok(Some(order))
}

fn facts(m: RegionRelation) -> Facts {
    use Location::*;
    let reverse = m.covered_by() && m.dimension(Interior, Interior) == D::Area
        && m.dimension(Interior, Boundary) == D::Empty && m.dimension(Boundary, Boundary) == D::Empty;
    Facts {
        contact: m.intersects(), common_area: m.intersection_dimension() == D::Area,
        covers: [m.covers(), m.covered_by()], inside: [m.contains_in_interior(), reverse],
    }
}

/// 以原始九格的反例位置判定，独立于生产侧的组合谓词、方向选择和入选逻辑。
fn fails(rule: SceneRule, m: RegionRelation, order: Option<Ordering>) -> bool {
    use Location::*;
    let cell = |a, b| {
        if rule.pair.is_some_and(|[left, right]| left > right) { m.dimension(b, a) }
        else { m.dimension(a, b) }
    };
    let outside = cell(Exterior, Interior) != D::Empty || cell(Exterior, Boundary) != D::Empty;
    match rule.requirement {
        Test::Clearance(_) => !matches!(order, None | Some(Equal | Greater)),
        Test::Disjoint => [Interior, Boundary].into_iter().any(|a|
            [Interior, Boundary].into_iter().any(|b| cell(a, b) != D::Empty)),
        Test::NoCommonInterior => cell(Interior, Interior) != D::Empty,
        Test::Covers(_) => outside || order == Some(Less),
        Test::ContainsInInterior => outside || cell(Interior, Interior) == D::Empty
            || cell(Boundary, Boundary) != D::Empty || cell(Boundary, Interior) != D::Empty,
    }
}

fn append(
    out: &mut Buffer<'_, u32>, value: Option<PreparedResult<'_, u32>>, cancel: CancellationToken<'_>,
) -> Result<u32> {
    if let Some(value) = value {
        let start = out.len();
        out.extend(value.as_slice(), cancel)?;
        require(&out.as_slice()[start..] == value.as_slice())?;
    }
    word(out.len())
}

/// @brief 闭邻域、所有指定对与全批违规的并集。每个候选只求一次九格和材料距离。
/// @pre plan 已证完整。正包覆余量另求真边界距离，孔壁和岛边均参与。
/// @post 以全批在先、指定在后、组内原序列出全部冲突。任一错误终止整表。
/// @complexity 按实际候选、适用规则和精确几何计费，另存结果和单对峰值。无跨调用缓存。
pub(super) fn evaluate<'l>(
    objects: &[Object<'_>], rules: &[SceneRule], radius: u64, plan: &Plan<'_>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Table<'l>> {
    let mut table = Table {
        rows: Buffer::new(ledger, 0)?, conflicts: Buffer::new(ledger, 0)?, witnesses: Buffer::new(ledger, 0)?,
    };
    for &pair in plan.pairs() {
        observe(cancel)?;
        let inputs = pair.map(|id| objects[id as usize].1);
        let (all, direct) = plan.scopes(rules, pair);
        let mut margin = false;
        for &id in direct {
            observe(cancel)?;
            margin |= matches!(rules[id as usize].requirement, Test::Covers(1..));
        }
        let nearest = witness(inputs.map(material), ledger, cancel)?;
        let edge = if margin { witness(inputs.map(Source::Boundary), ledger, cancel)? } else { None };
        let matrix = relation::prepare(inputs, cancel, ledger)?;
        let mut w = Arena::new(ledger, cancel)?;
        let distance = import(&mut w, &nearest)?;
        let boundary = import(&mut w, &edge)?;
        require(boundary.is_some() == (margin && distance.is_some()))?;
        require(matrix.intersects() == (compare(&mut w, distance, 0)? == Some(Equal)))?;
        let order = compare(&mut w, distance, radius)?;
        let start = table.conflicts.len();
        let predicates = facts(matrix);
        for &id in all.iter().chain(direct) {
            observe(cancel)?;
            let rule = rules[id as usize];
            let result = match rule.requirement {
                Test::Clearance(nm) => compare(&mut w, distance, nm)?,
                Test::Covers(nm @ 1..) => compare(&mut w, boundary, nm)?,
                _ => None,
            };
            let hit = scene::select(rule, predicates, result);
            require(hit == fails(rule, matrix, result))?;
            if hit { table.conflicts.push(id, cancel)?; }
        }
        let end = table.conflicts.len();
        let keep = scene::retain(order, !direct.is_empty(), end - start);
        require(keep == (matches!(order, Some(Less | Equal)) || start != end || !direct.is_empty()))?;
        if !keep { continue; }
        let begin = word(table.witnesses.len())?;
        let mid = append(&mut table.witnesses, nearest, cancel)?;
        let last = append(&mut table.witnesses, edge, cancel)?;
        table.rows.push(Row {
            pair, matrix, order, hits: [word(start)?, word(end)?], proof: [begin, mid, last],
        }, cancel)?;
    }
    Ok(table)
}
