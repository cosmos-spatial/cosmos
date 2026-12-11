use super::{storage::ArrangementComponent, subdivision::Subdivision};
use crate::{event_merge::compare::Comparison, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

/// 把旧半边的左侧转接放到链尾与后一链首之间。在链内经过二价点时沿同一方向继续。
/// T_L(p)=q 等价于 T_R(twin(q))=twin(p)。左右各覆盖整个半边域一次，均为置换。
pub(super) fn successors(
    subdivision: &Subdivision<'_, '_, '_, '_>,
    left: &mut [usize],
    right: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut connect = |from, to| {
        left[from] = to;
        right[to ^ 1] = from ^ 1;
    };
    for atom in 0..subdivision.rotation.events().edge_count() {
        observe(cancel)?;
        let chain = subdivision.subedges(atom).ok_or_else(invalid)?;
        for edge in chain.start..chain.end - 1 {
            connect(2 * edge, 2 * (edge + 1));
            connect(2 * (edge + 1) + 1, 2 * edge + 1);
        }
        for half in [2 * atom, 2 * atom + 1] {
            let old_next = subdivision.rotation.half_edge(half).ok_or_else(invalid)?.left_next;
            let last = subdivision.first_half(half ^ 1) ^ 1;
            connect(last, subdivision.first_half(old_next));
        }
    }
    Ok(())
}

/// 枚举左侧置换的闭合轨道，标记每个半边恰一次。桥的两个方向可以进入同一周期。
/// O(H) 时间，H 为细分半边数。取消后可重新初始化同一批槽。
pub(super) fn cycles(
    next: &[usize],
    cycles: &mut [usize],
    starts: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    initialize(cycles, cancel)?;
    let mut count = 0;
    for start in 0..next.len() {
        observe(cancel)?;
        if cycles[start] != usize::MAX {
            continue;
        }
        starts[count] = start;
        let mut half = start;
        loop {
            observe(cancel)?;
            let slot = cycles.get_mut(half).ok_or_else(invalid)?;
            if *slot != usize::MAX {
                return Err(invalid());
            }
            *slot = count;
            half = next[half];
            if half == start {
                break;
            }
        }
        count += 1;
    }
    Ok(count)
}

/// @brief 按共享顶点访问骨架分量，在各分量真实最左顶点选择向西扇区。
/// @pre 细分后的内部无交或重叠，每个顶点关联至少一条非零边，极值补齐。
/// @post 每顶点归属唯一分量，分量外部编号指向其自身向西扇区的左周期。
/// @complexity V'、H' 为细分点和半边数，K 为新极值数，D 为各分量最左原顶点的度之和。
/// 时间 O(V'+H'+(K+D)L³)，工作队列 V' 槽，L 为数值分量位许可。
pub(super) fn components(
    subdivision: &Subdivision<'_, '_, '_, '_>,
    left_cycles: &[usize],
    vertices: &mut [usize],
    output: &mut [ArrangementComponent],
    queue: &mut [usize],
    cmp: &mut Comparison<'_, '_>,
) -> Result<usize> {
    initialize(vertices, cmp.cancel)?;
    let original = subdivision.rotation.events().point_count();
    let mut count = 0;
    // 每个分量仍包含原子边端点。首个未访问原顶点已是本分量的字典序最小原点。
    for start in 0..original {
        observe(cmp.cancel)?;
        if vertices[start] != usize::MAX {
            continue;
        }
        let mut leftmost = start;
        let (mut head, mut tail) = (0, 1);
        queue[0] = start;
        vertices[start] = count;
        while head != tail {
            observe(cmp.cancel)?;
            let vertex = queue[head];
            head += 1;
            if vertex >= original
                && cmp.points(
                    subdivision.point(vertex).ok_or_else(invalid)?,
                    subdivision.point(leftmost).ok_or_else(invalid)?,
                    None,
                )? == Ordering::Less
            {
                leftmost = vertex;
            }
            for half in subdivision.outgoing(vertex).ok_or_else(invalid)? {
                observe(cmp.cancel)?;
                let end = subdivision.destination(half);
                if vertices[end] == usize::MAX {
                    vertices[end] = count;
                    queue[tail] = end;
                    tail += 1;
                }
            }
        }
        let west = subdivision.west_predecessor(leftmost, cmp)?;
        output[count] = ArrangementComponent { leftmost_vertex: leftmost, exterior_cycle: left_cycles[west] };
        count += 1;
    }
    Ok(count)
}

fn initialize(values: &mut [usize], cancel: CancellationToken<'_>) -> Result<()> {
    for slot in values {
        observe(cancel)?;
        *slot = usize::MAX;
    }
    Ok(())
}
