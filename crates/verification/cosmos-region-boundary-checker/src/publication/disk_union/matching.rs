use crate::{
    Disk, disk_contacts::{check, count, order::Orders},
    error::{cancel_at, capacity_error, observe, observe_at, rejected, require},
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{DiskContactKind, disk_contacts};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
struct Match {
    other: usize,
    retained: [usize; 2],
}

/// 每条记录为已核完整相交图的一个连通组。相等的源号表示完整圆，
/// 否则两源严格穿越且按原位置递增。
pub(super) struct Matching<'l>(BudgetedScratch<'l, [usize; 2]>);

impl Matching<'_> {
    pub(super) fn groups(&self) -> &[[usize; 2]] { self.0.as_slice() }
}

/// @brief 筛出具有互离单盘或非外切两盘结构的批次。
/// @pre `n` 为原批次中的正直径数。所有暂存由同一个账目计量。
/// @post 输入组间严格分离。每组完整保留材料，内含和重合组记录其最大圆。
/// @return 闭盒对超过 n、存在外切或源有多个真邻居时返回 None。执行错误原传。
/// @complexity N 个原输入、n 个非空源，计数 O(N+n log(n+1))。仅枚举 B≤n 的闭盒对，
/// 时间 O((n+B) log(n+1))，存储 O(n)，不按真实全局命中数申请。
pub(super) fn prove<'l>(
    input: &[Disk], n: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Matching<'l>>> {
    prove_with(input, n, ledger, cancel, || {}, core::convert::identity)
}

pub(super) fn prove_with<'l>(
    input: &[Disk], n: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_visit: impl FnOnce(),
    mut adjust_proposal: impl FnMut([usize; 2]) -> [usize; 2],
) -> Result<Option<Matching<'l>>> {
    let mut orders = Orders::build(input, n, ledger, cancel)?;
    let validation = ErrorStage::CandidateValidation;
    let mut remaining = count::expected(input, &orders, ledger, cancel).map_err(cancel_at(validation))?;
    let mut boxes = 0usize;
    for &per_source in remaining.as_slice() {
        observe_at(cancel, validation)?;
        let room = n - boxes;
        if per_source > room as u64 { return Ok(None); }
        boxes += usize::try_from(per_source).map_err(|_| capacity_error())?;
    }

    let mut neighbors = BudgetedScratch::try_allocate(ledger, n)?;
    for _ in 0..n {
        observe(cancel)?;
        neighbors.push(None::<Match>)?;
    }
    let mut previous = None;
    let mut eligible = true;
    let mut hits = 0usize;
    before_visit();
    let visited = orders.visit(cancel, |dense @ [a, b], original @ [first, second]| {
        observe_at(cancel, validation)?;
        let pair = check::consume_box(input, dense, original, remaining.as_mut_slice(), &mut previous)?;
        let exact = disk_contacts::classify(pair.map(|d| (d.center.x(), d.center.y(), d.diameter_nm)));
        require(exact == check::relation(pair))?;
        use DiskContactKind::*;
        let retained = match exact {
            None => return Ok(()),
            Some(ExternalTangent) => { eligible = false; return Ok(()); }
            Some(Crossing) => [first, second],
            Some(Coincident | FirstContainsSecond | FirstContainsSecondTangent) => [first; 2],
            Some(SecondContainsFirst | SecondContainsFirstTangent) => [second; 2],
        };
        let entries = neighbors.as_mut_slice();
        if entries.get(a).ok_or_else(rejected)?.is_some() || entries.get(b).ok_or_else(rejected)?.is_some() {
            eligible = false;
        }
        hits += 1;
        entries[a] = Some(Match { other: b, retained });
        entries[b] = Some(Match { other: a, retained });
        Ok(())
    }).map_err(cancel_at(validation))?;
    require(visited == boxes)?;
    for &left in remaining.as_slice() {
        observe_at(cancel, validation)?;
        require(left == 0)?;
    }
    if !eligible { return Ok(None); }

    let groups = n.checked_sub(hits).ok_or_else(rejected)?;
    let mut out = BudgetedScratch::try_allocate(ledger, groups)?;
    for (i, (&source, partner)) in orders.source().iter().zip(neighbors.as_slice()).enumerate() {
        observe(cancel)?;
        match partner {
            None => out.push([source; 2])?,
            Some(pair) if i < pair.other => {
                let other = *orders.source().get(pair.other).ok_or_else(rejected)?;
                let retained = adjust_proposal(pair.retained);
                observe_at(cancel, validation)?;
                certify_group(input, [source, other], retained)?;
                out.push(retained)?;
            }
            Some(_) => {}
        }
    }
    require(out.as_slice().len() == groups)?;
    Ok(Some(Matching(out)))
}

/// 独立地从原两侧核查裁减。包含关系由原圆周几何建立，保留直径较大的一侧。
/// 同圆按较小原序号折叠。真横交两侧均须保留，且保持源顺序。
fn certify_group(input: &[Disk], original @ [a, b]: [usize; 2], retained: [usize; 2]) -> Result<()> {
    let [first, second] = [input[a], input[b]];
    use DiskContactKind::*;
    match check::relation([first, second]) {
        Some(Crossing) => require(retained == original),
        Some(Coincident | FirstContainsSecond | FirstContainsSecondTangent
            | SecondContainsFirst | SecondContainsFirstTangent) => {
            let larger = if first.diameter_nm >= second.diameter_nm { a } else { b };
            require(retained == [larger; 2])
        }
        _ => Err(rejected()),
    }
}
