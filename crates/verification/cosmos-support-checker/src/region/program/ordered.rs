use super::*;

#[derive(Clone, Copy, Default)]
struct Summary {
    // 0 表示没有有效强制指令，其余为原指令位置加 1。
    last_force: usize,
    suffix_flip: bool,
}

pub(super) fn control_bytes() -> usize {
    size_of::<(
        [BudgetedScratch<'_, Summary>; 3], [BudgetedScratch<'_, Option<usize>>; 5],
        [Summary; 8], [Option<usize>; 8], [MaterialStep; 6],
        [usize; 18], [bool; 6], [Result<()>; 6],
    )>()
}

fn leaf(step: MaterialStep, position: usize, covered: bool) -> Summary {
    use MaterialBooleanOperation::*;
    match step.operation {
        Union | Difference if covered => Summary { last_force: position + 1, suffix_flip: false },
        Intersection if !covered => Summary { last_force: position + 1, suffix_flip: false },
        SymmetricDifference if covered => Summary { last_force: 0, suffix_flip: true },
        _ => Summary::default(),
    }
}

fn join(before: Summary, after: Summary) -> Summary {
    if after.last_force > 0 { return after; }
    Summary { last_force: before.last_force, suffix_flip: before.suffix_flip ^ after.suffix_flip }
}

/// 独立于 Producer 的一元真值表。原顺序中最后一次有效的强制指令覆盖之前的材料，
/// 其后的有效对称差决定翻转奇偶。每次角色变化只更新该角色命中的原指令位置。
pub(super) fn verify(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    steps: &[MaterialStep], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut heads = slots::<Option<usize>>(ledger, candidate.input_count(), cancel)?;
    let mut earlier = slots::<Option<usize>>(ledger, steps.len(), cancel)?;
    let base = steps.len().checked_next_power_of_two().ok_or_else(overflow)?;
    let size = base.checked_mul(2).ok_or_else(overflow)?;
    let mut nodes = slots::<Summary>(ledger, size, cancel)?;
    let nodes = nodes.as_mut_slice();
    for (position, &step) in steps.iter().enumerate() {
        observe(cancel)?;
        let head = heads.as_mut_slice().get_mut(step.role).ok_or_else(rejected)?;
        earlier.as_mut_slice()[position] = head.replace(position);
        nodes[base + position] = leaf(step, position, false);
    }
    for index in (1..base).rev() {
        observe(cancel)?;
        nodes[index] = join(nodes[index * 2], nodes[index * 2 + 1]);
    }
    visit_role_states(candidate, ledger, cancel, |face, change| {
        if let Some((role, covered)) = change {
            let mut current = heads.as_slice()[role];
            while let Some(position) = current {
                observe(cancel)?;
                let mut index = base + position;
                nodes[index] = leaf(steps[position], position, covered);
                while index > 1 {
                    index /= 2;
                    nodes[index] = join(nodes[index * 2], nodes[index * 2 + 1]);
                }
                current = earlier.as_slice()[position];
            }
            return Ok(());
        }
        let result = nodes[1];
        let force = result.last_force.checked_sub(1).is_some_and(|position| steps[position].operation == Union);
        let expected = if force ^ result.suffix_flip { Inside } else { Outside };
        require(candidate.member(face) == Some(expected))
    })
}
