//! 检查器使用最低锚、纵向探测及按半边目录构造的广度优先森林。
use super::{
    Arrangement, Buffer, Coverage, Fragments, Geometry, Incidence, NONE, Operation, Rotation,
    absolute, audit::Tally, filled,
};
use crate::error::{observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
struct Node {
    // parent 是从父周期出发的半边号。根以半边总数标记。
    parent: usize,
    child: usize,
    sibling: usize,
}

/// 仅用实际半边的周期号和对侧周期号建邻接，独立于构造时的 next 遍历。
fn forest<'l>(
    rotation: &Rotation<'_>, roots: &[[usize; 2]], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, Node>> {
    let cycles = rotation.cycles.as_slice();
    let count = rotation.cycle_count;
    let mut neighbors = BudgetedScratch::try_allocate(ledger, cycles.len())?;
    let mut first = filled(ledger, count, NONE, cancel)?;
    for (half, &left) in cycles.iter().enumerate() {
        observe(cancel)?;
        let head = &mut first.as_mut_slice()[left];
        neighbors.push(*head)?;
        *head = half;
    }
    let mut queue = BudgetedScratch::try_allocate(ledger, count)?;
    let mut result = filled(ledger, count, Node { parent: NONE, child: NONE, sibling: NONE }, cancel)?;
    let nodes = result.as_mut_slice();
    for &[root, _] in roots {
        observe(cancel)?;
        require(nodes[root].parent == NONE)?;
        nodes[root].parent = cycles.len();
        queue.push(root)?;
    }
    let mut read = 0;
    while read < queue.as_slice().len() {
        observe(cancel)?;
        let at = queue.as_slice()[read];
        read += 1;
        let mut half = first.as_slice()[at];
        while half != NONE {
            observe(cancel)?;
            let right = cycles[half ^ 1];
            if nodes[right].parent == NONE {
                nodes[right].parent = half;
                nodes[right].sibling = nodes[at].child;
                nodes[at].child = right;
                queue.push(right)?;
            }
            half = neighbors.as_slice()[half];
        }
    }
    require(read == count)?;
    Ok(result)
}

/// @brief 用原指令的末次决定和后缀异或核对每个周期，再核对真实发布采用的半边选择。
/// @pre 环序与每次经过已核验。每个位置的成员位由闭链唯一决定，跨任一树边仅翻转。
/// @post 覆盖所有周期，包括两侧结果相同的原子、没有任何输出边的材料和分离的孔。
/// @complexity 除纵射外 O(A+C) 依次读半边与森林，每次位置更新或周期求值 O(log(N+1))。
pub(super) fn check(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, candidate: &Coverage<'_, 2>,
    table: &Incidence<'_>, ops: &[Operation], ledger: &ResourceLedger, writes: Option<&[usize]>,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let rotation = &candidate.rotation;
    let cycles = rotation.cycles.as_slice();
    let scores = candidate.windings.as_slice();
    require(candidate.selection == 0b1100 && scores.len() == rotation.cycle_count)?;
    require(writes.is_none_or(|w| w.len() == scores.len()))?;
    let check_cycle = |tally: &Tally<'_, '_>, at: usize| -> Result<()> {
        let (expected, last) = tally.decision()?;
        require(scores[at] == expected && writes.is_none_or(|w| w[at] == last))
    };
    let mut hits = Buffer::new(ledger, 0)?;
    let mut roots = Buffer::new(ledger, 0)?;
    absolute::vertical(g, f, a, rotation, ledger, NONE, Some, |last, edge, crossing| {
        match crossing {
            -1 | 1 => *last = hits.push([*last, edge], cancel)?,
            _ => require(crossing == 0)?,
        }
        Ok(())
    }, |cycle, last| roots.push([cycle, last], cancel).map(|_| ()))?;
    let mut forest = forest(rotation, roots.as_slice(), ledger, cancel)?;
    let nodes = forest.as_mut_slice();
    let mut tally = Tally::new(ops, ledger, cancel)?;
    let mut visited = 0usize;
    for &[root, start] in roots.as_slice() {
        observe(cancel)?;
        for entering in [true, false] {
            let mut event = start;
            while event != NONE {
                observe(cancel)?;
                let [previous, edge] = hits.as_slice()[event];
                table.cross(edge, cancel, |i| tally.flip(i))?;
                event = previous;
            }
            if !entering { break; }
            let mut at = root;
            check_cycle(&tally, at)?;
            visited += 1;
            loop {
                observe(cancel)?;
                let child = nodes[at].child;
                if child != NONE {
                    nodes[at].child = nodes[child].sibling;
                    at = child;
                    table.cross(nodes[at].parent / 2, cancel, |i| tally.flip(i))?;
                    check_cycle(&tally, at)?;
                    visited += 1;
                } else if at != root {
                    let half = nodes[at].parent;
                    table.cross(half / 2, cancel, |i| tally.flip(i))?;
                    at = cycles[half];
                } else {
                    break;
                }
            }
        }
        require(tally.decision()?.0 == [0, 0])?;
    }
    require(visited == scores.len())?;
    for half in 0..cycles.len() {
        observe(cancel)?;
        let left = scores[cycles[half]][1] == 1;
        let right = scores[cycles[half ^ 1]][1] == 1;
        require(candidate.material(half) == left && candidate.selects(half) == (left && !right))?;
    }
    Ok(())
}
