//! 具名四owner消费者；断言和格式化均在运行helper返回后执行。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul};
use cosmos_index::{Domain, U64KeySource, check_permutation, permutation_control_cost, stable_sort, u64_index_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, two_buffer_control_cost};

struct Item;
const _: () = assert!(size_of::<&ResourceLedger>() <= size_of::<ResourceLedger>());

/// 固定成功宿主：三个u64和一个u8 owner同时存活，先排序再完整排列适配。
/// 结果槽按批准帧表顺序复用，真实来源读取完成后结束借用；错误由RAII
/// 先归还实际块再退账，不在helper内断言、格式化、复制或注入错误。
fn run_permutation_owned<K>(
    source: &U64KeySource<'_,K>, new_domain: &Domain<K>, p_layout: BufferLayout<u64>,
    q_layout: BufferLayout<u64>, inverse_layout: BufferLayout<u64>, marks_layout: BufferLayout<u8>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut allocation = BudgetedBuffer::try_allocate(ledger,p_layout);
    let mut p_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,q_layout);
    let mut q_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,inverse_layout);
    let mut inverse_owner = allocation?;
    let marks_allocation = BudgetedBuffer::try_allocate(ledger,marks_layout);
    let mut marks_owner = marks_allocation?;
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut inverse = inverse_owner.loan();
    let marks = marks_owner.loan();
    let sorted_result = stable_sort(source,&mut p,&mut q,cancel);
    let sorted = sorted_result?;
    let view_result = sorted.permutation(new_domain,&mut inverse,marks,cancel);
    let view = view_result?;
    if view.len() != 0 {
        let mut position_result = new_domain.position(0);
        let mut new_position = position_result?;
        position_result = view.to_old(new_position);
        let old_position = position_result?;
        let numeric_result = source.read(old_position); numeric_result?;
        position_result = view.to_new(old_position);
        new_position = position_result?;
        let _ = new_position;
    }
    Ok(())
}

/// 直接候选拒绝宿主：同一实际域为两侧，外借order单独计B；p/q owner
/// 仍真实存活，不制造排序视图或键来源，不释放前两块以偷减峰值。
fn run_rejected_owned<K>(
    order: &[u64], domain: &Domain<K>, p_layout: BufferLayout<u64>, q_layout: BufferLayout<u64>,
    inverse_layout: BufferLayout<u64>, marks_layout: BufferLayout<u8>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut allocation = BudgetedBuffer::try_allocate(ledger,p_layout);
    let _p_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,q_layout);
    let _q_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,inverse_layout);
    let mut inverse_owner = allocation?;
    let marks_allocation = BudgetedBuffer::try_allocate(ledger,marks_layout);
    let mut marks_owner = marks_allocation?;
    let mut inverse = inverse_owner.loan(); let marks = marks_owner.loan();
    let view_result = check_permutation(domain,domain,order,&mut inverse,marks,cancel);
    view_result?;
    Ok(())
}

// 固定字段宏只展开到调用方，不新建未登记规划函数或运行期费用项表。
macro_rules! plan {
    ($n:ident,$p:ident,$q:ident,$inverse:ident,$marks:ident,$input_bytes:ident,$control:ident,$limit:ident) => {
        let marks_bytes = checked_add($n/8,u64::from($n%8!=0)).unwrap();
        let $p = BufferLayout::<u64>::for_capacity($n).unwrap();
        let $q = BufferLayout::<u64>::for_capacity($n).unwrap();
        let $inverse = BufferLayout::<u64>::for_capacity($n).unwrap();
        let $marks = BufferLayout::<u8>::for_capacity(marks_bytes).unwrap();
        let $input_bytes = checked_mul($n,const {
            let bytes = size_of::<u64>();
            assert!(usize::BITS <= 64 || bytes <= u64::MAX as usize);
            bytes as u64
        }).unwrap();
        let e64 = two_buffer_control_cost::<u64>().unwrap();
        let e8 = two_buffer_control_cost::<u8>().unwrap();
        let c05a = u64_index_control_cost::<Item>().unwrap();
        let c05b = permutation_control_cost::<Item>().unwrap();
        let mut checked = checked_mul(e64,2);
        let mut arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let mut arithmetic_value = arithmetic.unwrap();
        checked = checked_mul(e8,2); arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let base_control = arithmetic.unwrap();
        checked = checked_add(arithmetic_value,base_control); arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        arithmetic_value = arithmetic.unwrap();
        checked = checked_add(arithmetic_value,c05a); arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let mut $control = arithmetic.unwrap();
        checked = checked_add($control,c05b); arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        $control = arithmetic.unwrap();
        checked = checked_add($p.allocation_bytes(),$q.allocation_bytes());
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let mut u64_payload = arithmetic.unwrap();
        checked = checked_add(u64_payload,$inverse.allocation_bytes());
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        u64_payload = arithmetic.unwrap();
        checked = checked_add(u64_payload,$marks.allocation_bytes());
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let total_payload = arithmetic.unwrap();
        checked = checked_add($input_bytes,$control);
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let mut $limit = arithmetic.unwrap();
        checked = checked_add($limit,total_payload);
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        $limit = arithmetic.unwrap();
    };
}

#[test]
fn exact_four_owner_success_budget_rejection_and_high_water() {
    let keys = [3,1,3,2,1];
    let source = U64KeySource::<Item>::new(&keys).unwrap(); let new = Domain::<Item>::new(5);
    let n = source.len();
    plan!(n,p,q,inverse,marks,input_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes,control,limit,limit).unwrap();
    run_permutation_owned(&source,&new,p,q,inverse,marks,&ledger,CancellationToken::empty()).unwrap();
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().borrowed,input_bytes); assert_eq!(ledger.snapshot().high_water,limit);
    ledger.seal().unwrap();
    println!("C05B={}; C05A={}; E64={}; E8={}; E={control}; B={input_bytes}; p={} q={} inverse={} marks={}; H={limit}",
        permutation_control_cost::<Item>().unwrap(),u64_index_control_cost::<Item>().unwrap(),
        two_buffer_control_cost::<u64>().unwrap(),two_buffer_control_cost::<u8>().unwrap(),
        p.allocation_bytes(),q.allocation_bytes(),inverse.allocation_bytes(),marks.allocation_bytes());
    let ledger = ResourceLedger::new(input_bytes,control,input_bytes+control,limit).unwrap();
    let before = ledger.snapshot();
    assert_eq!(run_permutation_owned(&source,&new,p,q,inverse,marks,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot(),before); ledger.seal().unwrap();
    assert!(matches!(ResourceLedger::new(input_bytes,control,input_bytes+control-1,limit),Err(error) if error.code==ErrorCode::BudgetExceeded));
    let ledger = ResourceLedger::new(input_bytes,control,limit-1,limit).unwrap();
    assert_eq!(run_permutation_owned(&source,&new,p,q,inverse,marks,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,limit-marks.allocation_bytes()); ledger.seal().unwrap();
}

#[test]
fn cancellation_and_real_candidate_rejection_release_four_owners_then_retry() {
    let keys = [3,1,3,2,1]; let source = U64KeySource::<Item>::new(&keys).unwrap();
    let new = Domain::<Item>::new(5); let n = source.len();
    plan!(n,p,q,inverse,marks,input_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes,control,limit,limit).unwrap();
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(run_permutation_owned(&source,&new,p,q,inverse,marks,&ledger,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0); assert_eq!(ledger.snapshot().high_water,limit);
    run_permutation_owned(&source,&new,p,q,inverse,marks,&ledger,CancellationToken::empty()).unwrap();
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().high_water,limit); ledger.seal().unwrap();
    let order = [0,1,1]; let domain = Domain::<Item>::new(3); let n = domain.len();
    plan!(n,p,q,inverse,marks,input_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes,control,limit,limit).unwrap();
    assert_eq!(run_rejected_owned(&order,&domain,p,q,inverse,marks,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0); assert_eq!(ledger.snapshot().high_water,limit);
    assert_eq!(order,[0,1,1]); ledger.seal().unwrap();
}
