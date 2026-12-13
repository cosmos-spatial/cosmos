//! 开原子的两侧及顶点周围的真实扇区，分别给出点在线、点在面的闭包成员资格。
use crate::algebraic::general::{buffer::filled, events::Arrangement, topology::Coverage};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Selected<'l> {
    pub(super) curves: BudgetedScratch<'l, bool>,
    pub(super) points: BudgetedScratch<'l, bool>,
}

/// @pre 已核对完整嵌入和两侧非负绕数。每个出半边左侧恰有一个入射开扇区。
/// @post 只选择未被更高维闭包吸收的公共开原子和顶点。
/// @complexity 每个顶点的出边环各访问一次，O(V+E) 时间及存储。
pub(super) fn select<'l>(
    a: &Arrangement<'_>, coverage: &Coverage<'_, 2>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Selected<'l>> {
    let n = a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    let mut curves = filled(ledger, n, false, cancel)?;
    for (i, curve) in curves.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        // 恰有一侧属于左材料、另一侧属于右材料，且没有共同开面。
        let members = |h| coverage.scores(h).map(|w| w > 0);
        *curve = matches!((members(2*i), members(2*i+1)),
            ([true,false], [false,true]) | ([false,true], [true,false]));
    }
    let mut points = filled(ledger, a.vertices.len(), false, cancel)?;
    for (v, point) in points.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        let (mut left, mut right, mut covered) = (false, false, false);
        for &h in coverage.ring(v) {
            observe(cancel)?;
            let [x,y] = coverage.scores(h);
            left |= x > 0;
            right |= y > 0;
            covered |= (x > 0 && y > 0) || curves.as_slice()[h/2];
        }
        *point = left && right && !covered;
    }
    Ok(Selected { curves, points })
}

/// 从已核对的来源经过反查。每条正向块边均贴有本侧材料。内部接缝若与另一侧相交，
/// 必有共同开面。无共同开面时双方都须有边经过。按端点反向标记正维覆盖，
/// 独立于生产选择和顶点环遍历。每条原片经过仅贡献其所在侧的一个位。
pub(super) fn verify(
    a: &Arrangement<'_>, coverage: &Coverage<'_, 2>, split: usize, selected: &Selected<'_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    const BOTH: u8 = 3;
    const COVERED: u8 = 4;
    let n = a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    require(selected.curves.as_slice().len() == n && selected.points.as_slice().len() == a.vertices.len())?;
    let mut roles = filled(ledger, n, 0u8, cancel)?;
    let mut vertices = filled(ledger, a.vertices.len(), 0u8, cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        roles.as_mut_slice()[pass.atom] |= if pass.fragment < split { 1 } else { 2 };
    }
    for (i, edge) in a.atoms.as_slice().iter().enumerate() {
        observe(cancel)?;
        let mask = roles.as_slice()[i];
        let area = [2*i, 2*i+1].into_iter()
            .any(|h| coverage.scores(h).into_iter().all(|w| w > 0));
        require(selected.curves.as_slice()[i] == (mask == BOTH && !area))?;
        let evidence = if area || mask == BOTH { mask | COVERED } else { mask };
        for v in edge.ends { vertices.as_mut_slice()[v] |= evidence; }
    }
    for (&actual, &mark) in selected.points.as_slice().iter().zip(vertices.as_slice()) {
        observe(cancel)?;
        require(actual == (mark == BOTH))?;
    }
    Ok(())
}
