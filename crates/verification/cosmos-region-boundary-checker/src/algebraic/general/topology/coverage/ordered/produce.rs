//! 最左外扇给初值，沿真实周期的 next 顺序进入未访问的对偶邻居，退栈撤销同一跨越。
use super::{
    Arrangement, Buffer, Fragments, Geometry, Incidence, NONE, Operation, Rotation,
    components, compose::Composition, filled,
};
use crate::error::{observe, require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
struct Frame {
    start: usize,
    next: usize,
    incoming: usize,
}

/// @pre 经过目录及旋转系统已经核对。各骨架上的每条输入限制链闭合。
/// @post 每周期赋值一次。跨树边对应的位置各翻转一次，回退撤销，根间状态全假。
/// @complexity 对偶 DFS O(A+C)，树边和水平锚穿越按其实际参与的指令数逐项 O(log N)。
pub(super) fn scores<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, rotation: &Rotation<'_>,
    table: &Incidence<'_>, ops: &[Operation], ledger: &'l ResourceLedger,
    mut writes: Option<&mut [usize]>,
) -> Result<BudgetedScratch<'l, [i64; 2]>> {
    let cancel = g.eval.cancel;
    let mut hits = Buffer::new(ledger, 0)?;
    let roots = components::horizontal(g, f, a, rotation, ledger, NONE, Some, |head, atom, crossing| {
        if crossing != 0 {
            *head = hits.push([atom, *head], cancel)?;
        }
        Ok(())
    })?;
    let cycles = rotation.cycles.as_slice();
    let count = rotation.cycle_count;
    let mut heads = filled(ledger, count, NONE, cancel)?;
    for (half, &cycle) in cycles.iter().enumerate() {
        observe(cancel)?;
        heads.as_mut_slice()[cycle] = half;
    }
    let mut output = filled(ledger, count, [-1i64; 2], cancel)?;
    let values = output.as_mut_slice();
    let mut tree = Composition::new(ops, ledger, cancel)?;
    let mut stack = filled(ledger, count, Frame { start: NONE, next: NONE, incoming: NONE }, cancel)?;
    let frames = stack.as_mut_slice();
    let initial = |mut at: usize, state: &mut Composition<'_, '_>| -> Result<()> {
        while at != NONE {
            observe(cancel)?;
            let [atom, previous] = hits.as_slice()[at];
            table.cross(atom, cancel, |pos| state.flip(pos))?;
            at = previous;
        }
        Ok(())
    };
    for root in roots.as_slice() {
        observe(cancel)?;
        let cycle = root.cycle;
        require(values[cycle][0] == -1)?;
        initial(root.winding, &mut tree)?;
        values[cycle] = tree.score();
        if let Some(last) = &mut writes { last[cycle] = tree.last_write(); }
        let first = heads.as_slice()[cycle];
        frames[0] = Frame { start: first, next: first, incoming: NONE };
        let mut depth = 1;
        while depth != 0 {
            observe(cancel)?;
            let frame = &mut frames[depth - 1];
            let half = frame.next;
            if half == NONE {
                if frame.incoming != NONE {
                    table.cross(frame.incoming, cancel, |pos| tree.flip(pos))?;
                }
                depth -= 1;
                continue;
            }
            let next = rotation.next.as_slice()[half];
            frame.next = if next == frame.start { NONE } else { next };
            let other = cycles[half ^ 1];
            if values[other][0] >= 0 { continue; }
            table.cross(half / 2, cancel, |pos| tree.flip(pos))?;
            values[other] = tree.score();
            if let Some(last) = &mut writes { last[other] = tree.last_write(); }
            require(depth < count)?;
            frames[depth] = Frame { start: half ^ 1, next: half ^ 1, incoming: half / 2 };
            depth += 1;
        }
        initial(root.winding, &mut tree)?;
        require(tree.score() == [0, 0])?;
    }
    for &value in values.iter() {
        observe(cancel)?;
        require(value[0] >= 0)?;
    }
    Ok(output)
}
