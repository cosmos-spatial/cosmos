use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_checker::{CheckedSourceTree, check_source_tree};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use super::checked::observe;

/// scratch申请前观察同token；真Checker回收scratch，失败归还F后本层释放。
/// Source/ledger及原输入保活同一候选；成功直接返回原Checked，无第二签发。
/// 失败保持原Error，取消不启动第二申请。n为源数，检查O(n)、控制O(1)，
/// 新动态容量仅完整u8位图；清理自身无新申请，无递归、回调或共享写。
pub(super) fn check_frozen<'s, 'i, 'l, K>(source: &'s U64KeySource<'i, K>,
    frozen: BudgetedBuffer<'l, u64, Frozen>, scratch_layout: BufferLayout<u8>,
    ledger: &'l ResourceLedger, token: CancellationToken<'_>,
) -> Result<CheckedSourceTree<'s, 'i, 'l, K>> {
    let observed = observe(token);
    if let Err(cancel_error) = observed {
        drop(frozen);
        return Err(cancel_error);
    }
    let allocated = BudgetedBuffer::<u8, Building>::try_allocate(ledger, scratch_layout);
    let scratch = match allocated {
        Ok(matched_scratch) => matched_scratch,
        Err(allocation_error) => {
            drop(frozen);
            return Err(allocation_error);
        }
    };
    let checked_result = check_source_tree(source, frozen, scratch, token);
    match checked_result {
        Ok(matched_checked) => Ok(matched_checked),
        Err(check_failure) => {
            let (check_error, returned) = check_failure;
            drop(returned);
            Err(check_error)
        }
    }
}
