use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_index::{Domain, DomainMarks, Frontier, traversal_control_cost};
use cosmos_memory::{BufferLayout, Dirty};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, two_buffer_control_cost};

struct Item;
struct Producer;
struct Checker;

fn planned_control() -> u64 {
    let c = traversal_control_cost::<Item,Producer,Checker>().unwrap();
    let e = two_buffer_control_cost::<u8>().unwrap()
        .checked_add(two_buffer_control_cost::<u64>().unwrap()).unwrap()
        .checked_add(c).unwrap();
    println!("C04={c}; E04={e}; 来源/前沿各72字节，两独立位图各2字节；规划路径和平台栈另核");
    e
}

#[test]
fn four_real_owners_independent_purposes_exact_budget_and_release() {
    let e = planned_control();
    let payload = 148;
    let source_layout = BufferLayout::<u64>::for_capacity(9).unwrap();
    let producer_layout = BufferLayout::<u8>::for_capacity(2).unwrap();
    let checker_layout = BufferLayout::<u8>::for_capacity(2).unwrap();
    let frontier_layout = BufferLayout::<u64>::for_capacity(9).unwrap();
    let ledger = ResourceLedger::new(0,e,e+payload,e+payload).unwrap();
    let mut source = BudgetedBuffer::try_allocate(&ledger,source_layout).unwrap();
    let mut producer = BudgetedBuffer::try_allocate(&ledger,producer_layout).unwrap();
    let mut checker = BudgetedBuffer::try_allocate(&ledger,checker_layout).unwrap();
    let mut front = BudgetedBuffer::try_allocate(&ledger,frontier_layout).unwrap();
    for i in 0..9 { source.loan().append(i).unwrap(); }
    let source = source.freeze(9).ok().unwrap();
    assert_eq!(ledger.snapshot().used,e+payload);
    assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,e+payload);
    let before = ledger.snapshot();
    assert!(matches!(BudgetedBuffer::try_allocate(&ledger,producer_layout),Err(error) if error.code==ErrorCode::BudgetExceeded));
    assert_eq!(ledger.snapshot(),before);
    let domain = Domain::<Item>::new(9);
    let mut producer_marks = DomainMarks::<_,Producer,Dirty>::prepare(&domain,producer.loan()).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    let mut checker_marks = DomainMarks::<_,Checker,Dirty>::prepare(&domain,checker.loan()).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    let mut frontier = Frontier::<_,Producer>::prepare(&domain,front.loan()).ok().unwrap();
    for &i in source.as_slice() { frontier.push(domain.position(i).unwrap()).unwrap(); }
    while let Some(active) = frontier.pop().unwrap() { producer_marks.mark(active).unwrap(); }
    assert!(producer_marks.all_marked(CancellationToken::empty()).unwrap());
    assert!(!checker_marks.all_marked(CancellationToken::empty()).unwrap());
    // Checker独立消费只读来源，不以Producer的标记驱动自己的完成。
    for &i in source.as_slice() { checker_marks.mark(domain.position(i).unwrap()).unwrap(); }
    assert!(checker_marks.all_marked(CancellationToken::empty()).unwrap());
    assert_eq!(source.as_slice(),&[0,1,2,3,4,5,6,7,8]);
    drop(frontier); drop(producer_marks); drop(checker_marks);
    drop(producer);
    assert_eq!(ledger.snapshot().used,e+146);
    drop(checker); drop(front);
    assert_eq!(ledger.snapshot().used,e+72);
    assert!(ledger.seal().is_err());
    drop(source);
    assert_eq!(ledger.snapshot().used,e);
    assert_eq!(ledger.snapshot().high_water,e+payload);
    ledger.seal().unwrap();
}

fn four_owner_failure(ledger: &ResourceLedger, cancel: CancellationToken<'_>, source_layout: BufferLayout<u64>, producer_layout: BufferLayout<u8>, checker_layout: BufferLayout<u8>, frontier_layout: BufferLayout<u64>) -> Result<()> {
    let source = BudgetedBuffer::try_allocate(ledger,source_layout)?;
    let mut producer = BudgetedBuffer::try_allocate(ledger,producer_layout)?;
    let checker = BudgetedBuffer::try_allocate(ledger,checker_layout)?;
    let front = BudgetedBuffer::try_allocate(ledger,frontier_layout)?;
    assert_eq!(source.capacity(),9); assert_eq!(checker.capacity(),2); assert_eq!(front.capacity(),9);
    let domain = Domain::<Item>::new(9);
    let foreign = Domain::<Item>::new(9);
    let dirty = DomainMarks::<_,Producer,Dirty>::prepare(&domain,producer.loan()).map_err(|(error,_)|error)?;
    let mut ready = dirty.reset(cancel).map_err(|(error,_)|error)?;
    ready.mark(foreign.position(0)?)?;
    Ok(())
}

#[test]
fn cancellation_and_contract_error_release_all_four_and_keep_high_water() {
    let e = planned_control();
    let source_layout = BufferLayout::<u64>::for_capacity(9).unwrap();
    let producer_layout = BufferLayout::<u8>::for_capacity(2).unwrap();
    let checker_layout = BufferLayout::<u8>::for_capacity(2).unwrap();
    let frontier_layout = BufferLayout::<u64>::for_capacity(9).unwrap();
    let ledger = ResourceLedger::new(0,e,e+148,e+148).unwrap();
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(four_owner_failure(&ledger,state.token(),source_layout,producer_layout,checker_layout,frontier_layout).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used,e);
    assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,e+148);
    assert_eq!(four_owner_failure(&ledger,CancellationToken::empty(),source_layout,producer_layout,checker_layout,frontier_layout).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(ledger.snapshot().used,e);
    assert_eq!(ledger.snapshot().high_water,e+148);
    ledger.seal().unwrap();
}
