use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_checker::{check_source_tree, source_tree_checker_control_cost};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::{common::{observe,read64}, copy::copy_fixture, cost::{self,Outcome}};

/// 同账目两块真实 owner，完整 copy→freeze→独立检查→读取→清理。
///
/// fixture 自身真实长度决定申请/冻结，坏 shape 不预筛或修复。Loan 先结束，
/// 正常 freeze 因完整复制而成功；失败分支仍完整归还并清理。scratch 由
/// Checker 消费回收，原 Frozen 由错误分支或已检值释放。O(n+W)/O(1) 控制，
/// 无断言、日志、Vec、回调或生成算法，不依赖 Producer，不发布。
pub fn run<K>(keys:&[u64],fixture:&[u64],allocation64:BufferLayout<u64>,allocation8:BufferLayout<u8>,
    ledger:&ResourceLedger,token:CancellationToken<'_>,
) -> Result<()> {
    let observed = observe(token);
    observed?;
    let source_result = U64KeySource::<K>::new(keys);
    let source = source_result?;
    let allocation_result = BudgetedBuffer::try_allocate(ledger,allocation64);
    let mut building = allocation_result?;
    {
        let owner_ref = &mut building;
        let mut loan = owner_ref.loan();
        let loan_ref = &mut loan;
        let copied = copy_fixture(fixture,loan_ref,token);
        copied?;
    }
    let expected = fixture.len();
    let freeze_result = building.freeze(expected);
    let frozen = match freeze_result {
        Ok(matched_frozen) => matched_frozen,
        Err(freeze_failure) => {
            let (freeze_error,recovered) = freeze_failure;
            drop(recovered);
            return Err(freeze_error);
        }
    };
    let scratch_result = BudgetedBuffer::try_allocate(ledger,allocation8);
    let scratch = scratch_result?;
    let source_ref = &source;
    let checked_result = check_source_tree(source_ref,frozen,scratch,token);
    let checked = match checked_result {
        Ok(matched_checked) => matched_checked,
        Err(check_failure) => {
            let (check_error,returned) = check_failure;
            drop(returned);
            return Err(check_error);
        }
    };
    {
        let checked_ref = &checked;
        let read_result = checked_ref.packed_for(source_ref);
        let packed = read_result?;
        let observed_words = packed.len();
        let mut invalid = observed_words != expected;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let nonempty = observed_words != 0;
        if nonempty {
            let mut numeric = read64(packed,0);
            let first = numeric?;
            numeric = read64(fixture,0);
            let original = numeric?;
            invalid = first != original;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        }
    }
    drop(checked);
    Ok(())
}

/// B 为两个非重叠完整输入，L=B+E+D64+D8，R=L−shortfall，全部受检。
///
/// E=HOST_PARENT+max(C07C,C03E64,HOST_K)。业务结束后真实 owner 全部清理，
/// 再 seal 并返回原业务结果及快照；入口取消不建立账目。O(n+W) 时间，
/// 两块固定动态存储，辅助控制 O(1)；断言与测试驱动均在外层。
pub fn checker_round_trip<K>(keys:&[u64],fixture:&[u64],shortfall:u64,token:CancellationToken<'_>) -> Result<Outcome> {
    let observed = observe(token);
    observed?;
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let key_len = keys.len();
    let word_len = fixture.len();
    let element_size = size_of::<u64>();
    let mut checked = checked_usize_to_u64(key_len);
    let mut numeric = checked.ok_or(size_error);
    let key_count = numeric?;
    checked = checked_usize_to_u64(word_len); numeric = checked.ok_or(size_error);
    let word_count = numeric?;
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_add(key_count,word_count); numeric = checked.ok_or(size_error);
    let borrowed_elements = numeric?;
    checked = checked_mul(borrowed_elements,element_bytes); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let allocation64_result = BufferLayout::<u64>::for_capacity(word_count);
    let allocation64 = allocation64_result?;
    let tree_result = SourceTreeLayout::new(key_count);
    let tree_layout = tree_result?;
    let nodes_usize = tree_layout.node_count();
    checked = checked_usize_to_u64(nodes_usize); numeric = checked.ok_or(size_error);
    let nodes = numeric?;
    let mut parents = 0;
    let nonempty = nodes != 0;
    if nonempty { parents = nodes - 1; }
    checked = checked_add(parents,key_count); numeric = checked.ok_or(size_error);
    let bits = numeric?;
    let byte_result = bitmap_storage_bytes(bits);
    let bitmap_bytes = byte_result?;
    checked = checked_usize_to_u64(bitmap_bytes); numeric = checked.ok_or(size_error);
    let bitmap_capacity = numeric?;
    let allocation8_result = BufferLayout::<u8>::for_capacity(bitmap_capacity);
    let allocation8 = allocation8_result?;
    numeric = source_tree_checker_control_cost::<K>();
    let c07c = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let entry = numeric?;
    checked = const { cost::helper::<K>() }; numeric = checked.ok_or(size_error);
    let helper_cost = numeric?;
    checked = const { cost::parent::<K>() }; numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let mut child = c07c;
    let mut larger = entry > child;
    if larger { child = entry; }
    larger = helper_cost > child;
    if larger { child = helper_cost; }
    checked = checked_add(parent,child); numeric = checked.ok_or(size_error);
    let control = numeric?;
    let allocation64_ref = &allocation64;
    let allocation8_ref = &allocation8;
    let payload64 = allocation64_ref.allocation_bytes();
    let payload8 = allocation8_ref.allocation_bytes();
    checked = checked_add(payload64,payload8); numeric = checked.ok_or(size_error);
    let payload = numeric?;
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = created?;
    let ledger_ref = &ledger;
    let run_result = run::<K>(keys,fixture,allocation64,allocation8,ledger_ref,token);
    let sealed = ledger_ref.seal();
    sealed?;
    let snapshot = ledger_ref.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
