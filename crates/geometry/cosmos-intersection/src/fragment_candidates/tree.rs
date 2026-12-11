//! 活动 Y 闭区间的最大值树，每个 Y 低端有唯一叶。
use crate::overlap_preflight::observe;
use cosmos_foundation::{CancellationToken, Result};
use core::ops::ControlFlow;

pub(super) fn clear(tree: &mut [usize], cancel: CancellationToken<'_>) -> Result<()> {
    for node in tree {
        observe(cancel)?;
        *node = 0;
    }
    Ok(())
}

/// 叶存非零高端秩，零表示未活动；内结点始终是两个子结点的最大值。
/// 从唯一叶更新到根，每次 O(log(N+1))，树为调用前已受检的完整二叉树。
pub(crate) fn set(tree: &mut [usize], lower: usize, upper: usize) {
    let mut node = tree.len() / 2 + lower - 1;
    tree[node] = upper;
    while node > 1 {
        node /= 2;
        tree[node] = tree[2 * node].max(tree[2 * node + 1]);
    }
}

/// 报出同时满足 active.low≤high 和 active.high≥low 的叶。
/// 每个未剪枝的完整子树至少产出一个命中，或跨过唯一的高端截止线。
/// O((1+M) log(N+1))，M 为本次命中数，循环只保存一份位置信息。
pub(crate) fn overlapping(
    tree: &[usize],
    [low, high]: [usize; 2],
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut(usize) -> Result<()>,
) -> Result<()> {
    let _ = visit_overlapping(tree, [low, high], cancel, |leaf| {
        emit(leaf)?;
        Ok(ControlFlow::Continue(()))
    })?;
    Ok(())
}

pub(super) fn visit_overlapping(
    tree: &[usize],
    [low, high]: [usize; 2],
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut(usize) -> Result<ControlFlow<()>>,
) -> Result<ControlFlow<()>> {
    let (mut node, mut start, mut width) = (1usize, 0usize, tree.len() / 2);
    loop {
        observe(cancel)?;
        // start 是零基叶索引，查询端点秩从一开始，故严格小于等价于闭区间内。
        if start < high && tree[node] >= low {
            if width > 1 {
                node *= 2;
                width /= 2;
                continue;
            }
            if let ControlFlow::Break(()) = emit(start)? {
                return Ok(ControlFlow::Break(()));
            }
        }
        // 跳过当前子树后，沿连续右子链返回到最近尚未访问的右兄弟。
        // 兄弟起点等于刚结束子树的尾后叶，向上只扩大该兄弟的覆盖宽度。
        let parents = node.trailing_ones();
        node >>= parents;
        if node == 0 {
            return Ok(ControlFlow::Continue(()));
        }
        start += width;
        width <<= parents;
        node += 1;
    }
}
