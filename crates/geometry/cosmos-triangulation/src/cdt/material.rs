use crate::{NONE, candidate::Candidate, invariant, mismatch, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 从无界面沿对偶连通图传播约束奇偶。每条源边的材料侧必须与有向输入一致。
/// 外孔、嵌套孔和错误环接续不能靠把其有限面标成任选材料通过。
pub(super) fn label(ledger: &ResourceLedger, mesh: &mut Candidate<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    let edges = mesh.edges.as_slice();
    let triangles = mesh.triangles.as_mut_slice();
    let mut state = BudgetedScratch::try_allocate_filled(ledger, triangles.len(), 0u8, cancel)?;
    let mut queue = BudgetedScratch::try_allocate(ledger, triangles.len())?;
    for edge in edges {
        observe(cancel)?;
        if edge.faces.contains(&NONE) {
            let id = if edge.faces[0] == NONE { edge.faces[1] } else { edge.faces[0] };
            enqueue(state.as_mut_slice(), &mut queue, id, edge.source != NONE)?;
        }
    }
    let mut head = 0;
    while let Some(&id) = queue.as_slice().get(head) {
        observe(cancel)?;
        head += 1;
        let material = state.as_slice()[id as usize] == 2;
        let triangle = &mut triangles[id as usize];
        triangle.material = material;
        for side in triangle.edges {
            let edge = edges[side as usize];
            let other = if edge.faces[0] == id { edge.faces[1] } else { edge.faces[0] };
            enqueue(state.as_mut_slice(), &mut queue, other, material != (edge.source != NONE))?;
        }
    }
    if queue.as_slice().len() != triangles.len() { return Err(invariant()); }
    for edge in edges {
        observe(cancel)?;
        if edge.source == NONE { continue; }
        let [left,right] = edge.faces.map(|face| face != NONE && triangles[face as usize].material);
        if left != edge.material_left || right == edge.material_left { return Err(mismatch()); }
    }
    Ok(())
}

fn enqueue(state: &mut [u8], queue: &mut BudgetedScratch<'_, u32>, id: u32, material: bool) -> Result<()> {
    if id == NONE { return if material { Err(mismatch()) } else { Ok(()) }; }
    let slot = &mut state[id as usize];
    let expected = 1 + u8::from(material);
    if *slot == 0 {
        *slot = expected;
        queue.push(id)?;
    } else if *slot != expected { return Err(mismatch()); }
    Ok(())
}
