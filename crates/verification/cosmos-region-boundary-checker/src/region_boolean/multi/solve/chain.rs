use super::*;

const IDENTITY: u8 = 2;

// 函数表下标为当前材料位。跨边只改该角色在原程序的全部出现。
fn truth(operation: MaterialBooleanOperation, right: bool) -> u8 {
    match (operation, right) {
        (Union, true) => 3,
        (Difference, true) | (Intersection, false) => 0,
        (SymmetricDifference, true) => 1,
        _ => IDENTITY,
    }
}

fn compose(left: u8, right: u8) -> u8 {
    let zero = (right >> (left & 1)) & 1;
    let one = (right >> (left >> 1)) & 1;
    zero | (one << 1)
}

/// @brief 维护每条原指令在当前真实面上的一元函数，沿对偶树正向进入和反向回退。
/// @pre steps 首项并入种子。按唯一实际掩模进行稀疏索引，命中的全部指令更新后才读根。
/// @complexity M 个指令、F 个真面、E 条子边、J 次实际展开，时间 O(M+F+E+J log(M+1))，
/// 空间 O(M+F+R)，R 为唯一角色数，不构建逐面逐角色表。
pub(super) fn solve(
    execution: &Execution<'_, '_>, faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    roles: &[usize], role_count: usize, steps: &[MaterialStep], members: &mut [Option<MaterialMember>],
) -> Result<()> {
    let cancel = execution.cancel;
    let mut heads = execution.slots::<Option<usize>>(role_count)?;
    let mut next = execution.slots::<Option<usize>>(steps.len())?;
    let mut active = execution.slots::<bool>(role_count)?;
    let base = steps.len().checked_next_power_of_two().ok_or_else(capacity_error)?;
    let cells = base.checked_mul(2).ok_or_else(capacity_error)?;
    let mut tree = BudgetedScratch::try_allocate_filled(execution.ledger, cells, IDENTITY, cancel)?;
    let tree = tree.as_mut_slice();
    for (position, step) in steps.iter().enumerate() {
        observe(cancel)?;
        let head = heads.as_mut_slice().get_mut(step.role).ok_or_else(invariant)?;
        next.as_mut_slice()[position] = head.replace(position);
        tree[base + position] = truth(step.operation, false);
    }
    for node in (1..base).rev() {
        observe(cancel)?;
        tree[node] = compose(tree[2 * node], tree[2 * node + 1]);
    }
    let skeleton = faces.components();
    let events = skeleton.rotation().events();
    walk_material_dual(faces, execution.slots(faces.face_count())?.as_mut_slice(),
        execution.slots(faces.face_count())?.as_mut_slice(), cancel, |face, crossing| {
        if let Some((half, entering)) = crossing {
            let edge = skeleton.half_edge(half).ok_or_else(invariant)?;
            let mut claims = events.edge_sources(edge.atom).ok_or_else(invariant)?;
            while let Some((id, direction)) = claims.checked_next()? {
                observe(cancel)?;
                let contour = events.source(id).ok_or_else(invariant)?.contour();
                let role = *roles.get(contour).ok_or_else(invariant)?;
                let inside = (direction != edge.direction) == entering;
                let actual = active.as_mut_slice().get_mut(role).ok_or_else(invariant)?;
                require(*actual != inside)?;
                *actual = inside;
                let mut hit = heads.as_slice()[role];
                while let Some(position) = hit {
                    observe(cancel)?;
                    let mut node = base + position;
                    tree[node] = truth(steps[position].operation, inside);
                    while node > 1 {
                        node /= 2;
                        tree[node] = compose(tree[2 * node], tree[2 * node + 1]);
                    }
                    hit = next.as_slice()[position];
                }
            }
            if !entering { return Ok(()); }
        }
        let result = if tree[1] & 1 == 1 { Inside } else { Outside };
        require(members.get_mut(face).ok_or_else(invariant)?.replace(result).is_none())
    })?;
    for &inside in active.as_slice() {
        observe(cancel)?;
        require(!inside)?;
    }
    Ok(())
}
