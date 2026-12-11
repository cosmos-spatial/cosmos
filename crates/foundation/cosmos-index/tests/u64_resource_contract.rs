//! 三owner固定消费者；断言及诊断在运行helper返回后执行，不进入算法控制帧。

use core::mem::size_of;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_usize_to_u64};
use cosmos_index::{U64KeySource,group_offsets,prefix_offsets,stable_sort,u64_index_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,two_buffer_control_cost};

struct Item;

// 第二份E03B入口D覆盖本helper的ledger引用；是费用覆盖，不是物理复用。
const _: () = assert!(size_of::<&ResourceLedger>() <= size_of::<ResourceLedger>());

/// 已批准固定运行帧；所有来源、Layout和费用均由外层在ledger前形成。
/// 最多三owner、一个顺序复用的申请结果槽；所有错误由RAII先归还再退账。
fn run_three_owned<K>(source: &U64KeySource<'_,K>, lengths: &[u64], p_layout: BufferLayout<u64>, q_layout: BufferLayout<u64>, scan_layout: BufferLayout<u64>, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let mut allocation = BudgetedBuffer::try_allocate(ledger,p_layout);
    let mut p_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,q_layout);
    let mut q_owner = allocation?;
    allocation = BudgetedBuffer::try_allocate(ledger,scan_layout);
    let mut scan_owner = allocation?;
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut out = scan_owner.loan();
    let view_result = stable_sort(source,&mut p,&mut q,cancel);
    let sorted = view_result?;
    let mut numeric_result = sorted.lower_bound(1,cancel); numeric_result?;
    numeric_result = sorted.upper_bound(3,cancel); numeric_result?;
    let range_result = sorted.equal_range(1,cancel);
    let query = range_result?;
    let _ = query;
    if sorted.len() != 0 {
        let mut position_result = sorted.source_at(0);
        let mut position = position_result?;
        numeric_result = source.resolve(position); numeric_result?;
        numeric_result = source.read(position); numeric_result?;
        position_result = source.position(0);
        position = position_result?;
        numeric_result = source.read(position); numeric_result?;
    }
    let mut scan_result = group_offsets(&sorted,&mut out,cancel);
    let mut scan = scan_result?;
    let _ = scan;
    // 前一个group结果的最后使用结束后才重新独占借用同一输出槽。
    scan_result = prefix_offsets(lengths,&mut out,cancel);
    scan = scan_result?;
    let _ = scan;
    Ok(())
}

// 宏只在测试规划处展开同一批准字段集，不引入第二个规划调用帧或闭包。
macro_rules! plan {
    ($keys:ident,$lengths:ident,$source:ident,$p:ident,$q:ident,$scan:ident,$b1:ident,$b2:ident,$control:ident,$limit:ident) => {
        let $source = U64KeySource::<Item>::new(&$keys).unwrap();
        let n = $source.len();
        let n_plus_one = checked_add(n,1).unwrap();
        let $p = BufferLayout::<u64>::for_capacity(n).unwrap();
        let $q = BufferLayout::<u64>::for_capacity(n).unwrap();
        let $scan = BufferLayout::<u64>::for_capacity(n_plus_one).unwrap();
        let $b1 = checked_mul(n,checked_usize_to_u64(size_of::<u64>()).unwrap()).unwrap();
        let $b2 = checked_mul(checked_usize_to_u64($lengths.len()).unwrap(),checked_usize_to_u64(size_of::<u64>()).unwrap()).unwrap();
        let cost03 = two_buffer_control_cost::<u64>().unwrap();
        let cost05 = u64_index_control_cost::<Item>().unwrap();
        let mut checked = checked_mul(cost03,2);
        let mut arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        let mut $control = arithmetic.unwrap();
        checked = checked_add($control,cost05);
        arithmetic = checked.ok_or(Error::new(ErrorCode::RepresentationCapacityExceeded));
        $control = arithmetic.unwrap();
        let mut $limit = checked_add($b1,$b2).unwrap();
        $limit = checked_add($limit,$control).unwrap();
        $limit = checked_add($limit,$p.allocation_bytes()).unwrap();
        $limit = checked_add($limit,$q.allocation_bytes()).unwrap();
        $limit = checked_add($limit,$scan.allocation_bytes()).unwrap();
    };
}

#[test]
fn exact_three_owner_budget_success_and_preallocation_rejection() {
    let keys = [3,1,3,2,1]; let lengths = [2,0,3];
    plan!(keys,lengths,source,p,q,scan,input_bytes,length_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes+length_bytes,control,limit,limit).unwrap();
    run_three_owned(&source,&lengths,p,q,scan,&ledger,CancellationToken::empty()).unwrap();
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().borrowed,input_bytes+length_bytes);
    assert_eq!(ledger.snapshot().high_water,limit);
    assert_eq!(keys,[3,1,3,2,1]); assert_eq!(lengths,[2,0,3]);
    ledger.seal().unwrap();
    println!("C05={}; E03B={}; E05={control}; B={}; p={} q={} scan={}; H={limit}",
        u64_index_control_cost::<Item>().unwrap(),two_buffer_control_cost::<u64>().unwrap(),input_bytes+length_bytes,
        p.allocation_bytes(),q.allocation_bytes(),scan.allocation_bytes());

    let ledger = ResourceLedger::new(input_bytes+length_bytes,control,input_bytes+length_bytes+control,limit).unwrap();
    let before = ledger.snapshot();
    assert_eq!(run_three_owned(&source,&lengths,p,q,scan,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot(),before);
    ledger.seal().unwrap();
    assert!(matches!(ResourceLedger::new(input_bytes+length_bytes,control,input_bytes+length_bytes+control-1,limit),Err(error) if error.code==ErrorCode::BudgetExceeded));
}

#[test]
fn later_allocation_rejection_releases_earlier_owners_and_preserves_high_water() {
    let keys = [3,1,3,2,1]; let lengths = [2,0,3];
    plan!(keys,lengths,source,p,q,scan,input_bytes,length_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes+length_bytes,control,limit-1,limit).unwrap();
    assert_eq!(run_three_owned(&source,&lengths,p,q,scan,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,input_bytes+length_bytes+control+p.allocation_bytes()+q.allocation_bytes());
    ledger.seal().unwrap();
}

#[test]
fn cancellation_and_scan_overflow_release_all_three_without_erasing_high_water() {
    let keys = [3,1,3,2,1]; let lengths = [2,0,3];
    plan!(keys,lengths,source,p,q,scan,input_bytes,length_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes+length_bytes,control,limit,limit).unwrap();
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(run_three_owned(&source,&lengths,p,q,scan,&ledger,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,limit);
    // 同一账目重试成功，不靠释放后回退H来获得虚假余量。
    run_three_owned(&source,&lengths,p,q,scan,&ledger,CancellationToken::empty()).unwrap();
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().high_water,limit);
    ledger.seal().unwrap();

    let keys = [3,1,3,2,1]; let lengths = [u64::MAX,1];
    plan!(keys,lengths,source,p,q,scan,input_bytes,length_bytes,control,limit);
    let ledger = ResourceLedger::new(input_bytes+length_bytes,control,limit,limit).unwrap();
    assert_eq!(run_three_owned(&source,&lengths,p,q,scan,&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(ledger.snapshot().used,control); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,limit);
    assert_eq!(keys,[3,1,3,2,1]); assert_eq!(lengths,[u64::MAX,1]);
    ledger.seal().unwrap();
}
