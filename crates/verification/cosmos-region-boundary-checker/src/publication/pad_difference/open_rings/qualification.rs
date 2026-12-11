use super::super::{kind::{Effect, Relation}, plan::{LocalDomain, separated}, shells::{Shell, Shells}};
use crate::error::observe;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::BudgetedScratch;

/// 三条原载体的稳定边号。D0、D1 是同一已证右并壳的实际暴露弧。
#[derive(Clone, Copy)]
pub(super) struct Cut {
    pub(super) pad: usize,
    pub(super) drills: [usize; 2],
}

/// @brief 从局部域的完整闭盒邻接中核实每个左壳恰有一个符合三圆切口的右壳。
/// @pre 未列在局部域的右壳已有严格闭盒排除证据。原左右壳各自闭包互离。
/// @return 任一组无法证明独立三圆切口时，把整个有界局部域交还既有通用差集。
/// @complexity 两侧至多 32 个壳，最坏 O(A·B) 次定宽判断，O(A) 个受控源号槽。
pub(super) fn certify<'l>(
    domain: &LocalDomain<'_, '_, 'l>, layers: &[Shells<'_>; 2], cancel: CancellationToken<'_>,
) -> Result<Option<BudgetedScratch<'l, Cut>>> {
    let [left, right] = domain.walks();
    let mut cuts = BudgetedScratch::try_allocate(domain.ledger(), left.len())?;
    for &id in left {
        observe(cancel)?;
        let pad = layers[0].get(id)?;
        if !pad.is_disk() { return Ok(None); }
        let mut cut = None;
        for &id in right {
            observe(cancel)?;
            let drill = layers[1].get(id)?;
            let [x, y] = pad.bounds;
            let [u, v] = drill.bounds;
            if separated(x, u) || separated(y, v) { continue; }
            if matches!(pad.effect(drill)?, Effect::Separate) { continue; }
            if cut.is_some() || !drill.is_union() { return Ok(None); }
            let Some(drills) = certify_three(pad, drill)? else { return Ok(None); };
            cut = Some(Cut { pad: pad.edges[0], drills });
        }
        let Some(cut) = cut else { return Ok(None); };
        cuts.push(cut)?;
    }
    Ok(Some(cuts))
}

fn certify_three(pad: &Shell, drill: &Shell) -> Result<Option<[usize; 2]>> {
    let p = pad.supports()[0];
    let [a, b] = [drill.supports()[0], drill.supports()[1]];
    let [left, right] = [p.relation(a)?, p.relation(b)?];
    let [inner, crossing] = match (left, right) {
        (Some(Relation::LeftContains), Some(Relation::Crossing)) => [0, 1],
        (Some(Relation::Crossing), Some(Relation::LeftContains)) => [1, 0],
        _ => return Ok(None),
    };
    if a.relation(b)? != Some(Relation::Crossing) { return Ok(None); }
    Ok(Some([drill.edges[inner], drill.edges[crossing]]))
}
