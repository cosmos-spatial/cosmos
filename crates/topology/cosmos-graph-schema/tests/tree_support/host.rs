use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::{SourceTreeCandidateView as View, source_tree_schema_control_cost};
use cosmos_index::U64KeySource;
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use super::{cost, copy::copy_fixture};

/// 同时保留真实Source/owner/Loan/View，按实际fixture长度申请后复制、解码。
/// helper入口先取消；任何退出均由原生作用域结束借用，owner真实归还后退账。
/// O(F)时间、一个F字块及O(1)控制空间；F为fixture长，无回调或树语义检查。
fn run_owned<K>(keys: &[u64], fixture: &[u64], allocation: BufferLayout<u64>, ledger: &ResourceLedger, token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { return Err(Error::new(ErrorCode::Cancelled)); }
    let source_result = U64KeySource::<K>::new(keys);
    let source = source_result?;
    let allocation_result = BudgetedBuffer::try_allocate(ledger,allocation);
    let mut owner = allocation_result?;
    let mut loan = owner.loan();
    let copied = copy_fixture(fixture,&mut loan,token);
    copied?;
    let packed = loan.as_slice();
    let view_result = View::from_packed(&source,packed,token);
    let view = view_result?;
    let probed = probe(&source,&view);
    probed?;
    Ok(())
}

/// 只核当前绑定、节点数和非空时的两个首值；不比较树语义。O(1)，无申请。
fn probe<'s,'i,'p,K>(source: &'s U64KeySource<'i,K>, view: &View<'s,'i,'p,K>) -> Result<()> {
    let binding = view.check_source(source);
    binding?;
    let count = view.node_count();
    let nonempty = count != 0;
    if nonempty {
        let mut numeric = view.left_or_source_value(0);
        let left = numeric?;
        numeric = view.right_value(0);
        let right = numeric?;
        let _ = left;
        let _ = right;
    }
    Ok(())
}

/// 两个真实只读范围在本fixture中不重叠，按实际借用字节B报价并单owner执行。
///
/// E=Ahost+max(E03B,C03E,C07A,Khost,Q03B)，L=B+E+D，R=L-shortfall。
/// 外层规划失败为外Err；ledger创建后保留业务Result，helper真实回收后seal，
/// seal失败为外Err，成功才返回结果/快照。O(F)时间/一个F字块，无跨调用保留；
/// 预算可能先于helper取消，平台栈/spill和OS/CRT共享设施另核。
pub fn round_trip<K>(keys: &[u64], fixture: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<cost::Outcome> {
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
    let requested = BufferLayout::<u64>::for_capacity(word_count);
    let allocation = requested?;
    numeric = two_buffer_control_cost::<u64>();
    let e03b = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let c03e = numeric?;
    numeric = source_tree_schema_control_cost::<K>();
    let c07a = numeric?;
    checked = const { cost::primitive::<K>() }; numeric = checked.ok_or(size_error);
    let primitive_cost = numeric?;
    checked = const { cost::query::<K>() }; numeric = checked.ok_or(size_error);
    let query_cost = numeric?;
    checked = const { cost::outer::<K>() }; numeric = checked.ok_or(size_error);
    let outer_cost = numeric?;
    let mut control = e03b;
    let mut larger = c03e > control;
    if larger { control = c03e; }
    larger = c07a > control;
    if larger { control = c07a; }
    larger = primitive_cost > control;
    if larger { control = primitive_cost; }
    larger = query_cost > control;
    if larger { control = query_cost; }
    checked = checked_add(outer_cost,control); numeric = checked.ok_or(size_error);
    control = numeric?;
    let payload = allocation.allocation_bytes();
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = created?;
    let run_result = run_owned::<K>(keys,fixture,allocation,&ledger,token);
    let sealed = ledger.seal();
    sealed?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
