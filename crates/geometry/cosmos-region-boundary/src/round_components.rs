//! 由已选接触边构造按原号寻址的分量候选。这里只处理有限图，不判定几何接触。

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
struct Node {
    parent: u32,
    weight: u32,
    least: u32,
}

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }
fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    Ok(())
}

/// 固定控制。候选冻结缓冲及交付控制由同一调用入口统一登记。
pub fn controls() -> u64 {
    size_of::<(
        [Result<BudgetedScratch<'_, Node>>; 4], [Node; 16], [usize; 48], [u32; 32],
        [&[Node]; 12], [&[[u32; 2]]; 6], [CancellationToken<'_>; 6], [Error; 10],
    )>() as u64
}

/// 每次只有较小树的根取得新父节点。深度每增一，所在树至少翻倍。
fn root(nodes: &[Node], mut i: u32) -> Result<u32> {
    for _ in 0..u32::BITS {
        let n = nodes.get(i as usize).ok_or_else(rejected)?;
        if n.weight == 0 { return Err(rejected()); }
        if n.parent == i { return Ok(i); }
        i = n.parent;
    }
    Err(rejected())
}

fn join(nodes: &mut [Node], [a, b]: [u32; 2]) -> Result<()> {
    let mut u = root(nodes, a)? as usize;
    let mut v = root(nodes, b)? as usize;
    if u == v { return Err(rejected()); }
    if nodes[u].weight < nodes[v].weight { core::mem::swap(&mut u, &mut v); }
    nodes[u].weight = nodes[u].weight.checked_add(nodes[v].weight).ok_or_else(capacity)?;
    nodes[u].least = nodes[u].least.min(nodes[v].least);
    nodes[v].parent = u32::try_from(u).map_err(|_| capacity())?;
    Ok(())
}

/// @brief 从各原号的材料存在标记和接触森林计算最小原号。用原号域之外的最大字表示空项。
/// @pre 至多 u32::MAX 个原号，边仅涉及有效项。调用方独占暂存并计入迭代器和缓冲控制。
/// @post 候选先写每个原号的代表，再写边的两端。仍须由检查侧绑定原几何与接触来源。
/// @complexity 森林至多 N−1 条边，O(N log(N+1)) 时间，O(N) 受控存储。错误时释放候选。
pub fn freeze<'l>(
    active: impl ExactSizeIterator<Item = bool>, edges: &[[u32; 2]],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u32, Frozen>> {
    observe(cancel)?;
    let count = active.len();
    u32::try_from(count).map_err(|_| capacity())?;
    if edges.len() > count.saturating_sub(1) { return Err(rejected()); }
    let mut nodes = BudgetedScratch::try_allocate(ledger, count)?;
    for (index, enabled) in active.enumerate() {
        observe(cancel)?;
        let id = u32::try_from(index).map_err(|_| capacity())?;
        nodes.push(Node { parent: id, weight: u32::from(enabled), least: id })?;
    }
    if nodes.as_slice().len() != count { return Err(rejected()); }
    for &edge in edges {
        observe(cancel)?;
        join(nodes.as_mut_slice(), edge)?;
    }

    let words = edges.len().checked_mul(2).and_then(|n| n.checked_add(count)).ok_or_else(capacity)?;
    let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| capacity())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        let all = nodes.as_slice();
        for node in all {
            observe(cancel)?;
            let id = if node.weight == 0 { u32::MAX } else { all[root(all, node.parent)? as usize].least };
            loan.append(id)?;
        }
        for &[i, j] in edges {
            observe(cancel)?;
            loan.append(i)?;
            loan.append(j)?;
        }
    }
    buffer.freeze(words).map_err(|(e, _)| e)
}
