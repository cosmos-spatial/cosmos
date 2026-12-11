use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_checker::CheckedSourceTree;
use cosmos_index::U64KeySource;
use cosmos_runtime::ResourceLedger;
use super::{checked::observe, plan::plan, produce::produce, check::check_frozen};

/// 构造、封存并独立检查真实Source，成功返回07C签发的同一调用内拥有值。
///
/// 入口先观察取消；Source、原输入及同一ledger必须覆盖返回Checked的寿命。
/// K仅需Sized。调用者已覆盖本组件控制费用及完整u64/u8申请；每块先锁
/// 额度再取得存储，所有失败先释放本组件取得的owner，保持原错误。
/// n为源出现数，时间O(n)、额外控制O(1)，动态容量为两列树及父/源位图；
/// 空源同样经历取消和独立检查，重复键不合并。无递归、unsafe、回调或
/// 共享写，不增加签发点，不保证树脱离Source/ledger独立存活或最终发布。
pub fn build_checked_source_tree<'s, 'i, 'l, K>(source: &'s U64KeySource<'i, K>,
    ledger: &'l ResourceLedger, token: CancellationToken<'_>,
) -> Result<CheckedSourceTree<'s, 'i, 'l, K>> {
    let observed = observe(token);
    observed?;
    let n = source.len();
    let planned = plan(n);
    let plans = planned?;
    let (layout, scratch_layout) = plans;
    let frozen_result = produce(source, layout, ledger, token);
    let frozen = frozen_result?;
    let checked_result = check_frozen(source, frozen, scratch_layout, ledger, token);
    checked_result
}
