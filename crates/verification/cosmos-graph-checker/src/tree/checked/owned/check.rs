use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::BudgetedBuffer;
use crate::common::observe;
use super::{CheckedOwnedSourceTree, verify::verify_owned_frozen};

/// 完整联合检查同一组合 Frozen 的原键与树列，消费并回收 scratch，成功持有原候选和真实来源。
///
/// 候选只读，来源当前对象存活；上层已按同次调用规划两 owner 及控制费用。
/// 入口取消优先于形状；错误归还原 Frozen，scratch 实际释放后才交接。
/// 叶源/父位在完整 reset 后扫描全部 N 节点，有限等势单射推出全部覆盖；
/// 向后孩子约束保证根可达且无环。允许重复键、非平衡树和任意左右号序。
/// n 为源数，时间 O(n)、位图 ceil((N−1+n)/8) 字节（空域0），新增申请
/// 均在调用前完成。无递归、回调、unsafe、并发共享写或最终结果发布。
pub fn check_owned_source_tree<'s, 'i, 'l, 'w, K>(
    source: &'s U64KeySource<'i, K>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
    mut scratch: BudgetedBuffer<'w, u8, Building>,
    token: CancellationToken<'_>,
) -> core::result::Result<CheckedOwnedSourceTree<'s, 'i, 'l, K>, (Error, BudgetedBuffer<'l, u64, Frozen>)> {
    let verified = {
        let borrowed = &candidate;
        let scratch_ref = &mut scratch;
        verify_owned_frozen(source, borrowed, scratch_ref, token)
    };
    let finished = finish_check(source, candidate, scratch, verified, token);
    finished
}

/// 先释放真实 scratch；已确认错误直接归还，不被迟到取消覆盖。
/// O(1) 库内控制/空间，释放按平台边界；不申请、不重试或签发第二状态。
fn finish_check<'s, 'i, 'l, 'w, K>(source: &'s U64KeySource<'i, K>,
    candidate: BudgetedBuffer<'l, u64, Frozen>, scratch: BudgetedBuffer<'w, u8, Building>,
    verified: Result<()>, token: CancellationToken<'_>,
) -> core::result::Result<CheckedOwnedSourceTree<'s, 'i, 'l, K>, (Error, BudgetedBuffer<'l, u64, Frozen>)> {
    drop(scratch);
    if let Err(error) = verified {
        let failure = (error, candidate);
        return Err(failure);
    }
    let handed = handoff_checked(source, candidate, token);
    handed
}

/// 唯一初次签发点，仅在同一调用完整 worker 成功且 scratch 已释放后调用。
/// 最后取消返回原 Frozen，只供终止清理；成功构造后无第二观察或可失败业务。
/// O(1) 时间/额外空间，无申请、回调、重绑、共享写或资源责任减计。
fn handoff_checked<'s, 'i, 'l, K>(source: &'s U64KeySource<'i, K>,
    candidate: BudgetedBuffer<'l, u64, Frozen>, token: CancellationToken<'_>,
) -> core::result::Result<CheckedOwnedSourceTree<'s, 'i, 'l, K>, (Error, BudgetedBuffer<'l, u64, Frozen>)> {
    let observed = observe(token);
    if let Err(error) = observed {
        let failure = (error, candidate);
        return Err(failure);
    }
    let assembled = CheckedOwnedSourceTree { source, candidate };
    Ok(assembled)
}

#[cfg(test)]
#[path = "contract/mod.rs"]
mod contract;
