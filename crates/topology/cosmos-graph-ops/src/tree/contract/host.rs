use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub};
use cosmos_graph_checker::{CheckedSourceTree, source_tree_read_control_cost};
use cosmos_index::U64KeySource;
use cosmos_runtime::ResourceLedger;
use super::super::{build_checked_source_tree, source_tree_build_checked_control_cost,
    plan::plan, checked::{observe,to_u64}};
use super::{scan::scan_all, cost};

pub(super) type Counts = (u64,u64);
pub(super) type Outcome = (cosmos_foundation::Result<Counts>,cosmos_runtime::LedgerSnapshot);

/// 完整输入到全部typed消费、owner释放及封账的具名受控宿主。
///
/// 入口取消先于规划和账目；B含全部keys，D64/D8取真实完整Layout，
/// E=Ahost+max(C07E,C07D)，R=L-shortfall全受检。Source/输入/ledger
/// 保活至同步消费结束，所有失败先清理，再封账且保持原原因。
/// n为源数，时间O(n)、额外控制O(1)，无Vec、断言、日志、回调或共享写。
pub(super) fn tree_round_trip<K>(keys: &[u64], shortfall: u64,
    token: CancellationToken<'_>) -> Result<Outcome> {
    let observed = observe(token);
    observed?;
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let key_len = keys.len();
    let element_size = core::mem::size_of::<u64>();
    let mut numeric = to_u64(key_len);
    let key_count = numeric?;
    numeric = to_u64(element_size);
    let element_bytes = numeric?;
    let mut checked = checked_mul(key_count, element_bytes);
    numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let source_result = U64KeySource::<K>::new(keys);
    let source = source_result?;
    let source_ref = &source;
    let n = source_ref.len();
    let planned = plan(n);
    let plans = planned?;
    let (layout, allocation8) = plans;
    let layout_ref = &layout;
    let allocation64 = layout_ref.allocation_layout();
    let allocation64_ref = &allocation64;
    let allocation8_ref = &allocation8;
    let payload64 = allocation64_ref.allocation_bytes();
    let payload8 = allocation8_ref.allocation_bytes();
    numeric = source_tree_build_checked_control_cost::<K>();
    let c_build = numeric?;
    numeric = source_tree_read_control_cost::<K>();
    let c_read = numeric?;
    checked = const { cost::parent::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let mut child = c_build;
    let larger = c_read > child;
    if larger { child = c_read; }
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    let control = numeric?;
    checked = checked_add(payload64, payload8);
    numeric = checked.ok_or(size_error);
    let payload = numeric?;
    checked = checked_add(borrowed, control);
    numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal, payload);
    numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit, shortfall);
    numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = created?;
    let ledger_ref = &ledger;
    let run_result = run(source_ref, keys, ledger_ref, token);
    drop(source);
    let finished = finish(run_result, ledger_ref, token);
    finished
}

/// 按真实生产入口取得唯一Checked，再交拥有式消费；O(n)，无额外动态容量。
pub(super) fn run<K>(source: &U64KeySource<'_,K>, keys: &[u64],
    ledger: &ResourceLedger, token: CancellationToken<'_>) -> Result<Counts> {
    let built = build_checked_source_tree(source, ledger, token);
    let checked = built?;
    let consumed = consume_checked(source, keys, checked, token);
    consumed
}

/// 先结束所有派生借用，再无条件释放Checked，最后传播扫描结果。
/// n为源数，O(n)时间/O(1)控制，无申请；错源或取消仍真实回收且不换token。
pub(super) fn consume_checked<K>(source: &U64KeySource<'_,K>, keys: &[u64],
    checked: CheckedSourceTree<'_,'_,'_,K>, token: CancellationToken<'_>) -> Result<Counts> {
    let scanned = {
        let checked_ref = &checked;
        scan_all(checked_ref, source, keys, token)
    };
    drop(checked);
    scanned
}

/// owner释放后才seal；已有错误保持，成功在seal后最终观察同token。
/// 最终观察后只有不可失败快照与组装，不执行后续业务。seal失败外层返回；
/// O(1)时间/控制，无申请、日志、回调或共享写，不冒充07C生产入口裁决。
pub(super) fn finish(run_result: Result<Counts>, ledger: &ResourceLedger,
    token: CancellationToken<'_>) -> Result<Outcome> {
    let sealed = ledger.seal();
    sealed?;
    let result;
    match run_result {
        Err(run_error) => result = Err(run_error),
        Ok(counts) => {
            let observed = observe(token);
            match observed {
                Ok(()) => result = Ok(counts),
                Err(cancel_error) => result = Err(cancel_error),
            }
        }
    }
    let snapshot = ledger.snapshot();
    let assembled = (result, snapshot);
    Ok(assembled)
}
