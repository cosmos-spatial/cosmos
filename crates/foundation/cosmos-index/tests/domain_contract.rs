use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_index::{Domain, DomainMarks, Frontier};
use cosmos_memory::{BufferLayout, Dirty, MarkOutcome, OwnedBuffer};

struct Item;
struct Producer;
struct Checker;

fn fail<T>(value: cosmos_foundation::Result<T>, code: ErrorCode) {
    match value { Err(error) => { assert_eq!(error.code, code); assert_eq!(error.stage, None); assert_eq!(error.input_index, None); }, Ok(_) => panic!("预期{code:?}") }
}

#[test]
fn same_domain_copy_and_same_type_same_length_foreign_rejection() {
    let a = Domain::<Item>::new(4);
    let b = Domain::<Item>::new(4);
    let position = a.position(2).unwrap();
    let copied = position;
    assert_eq!(a.resolve(position).unwrap(), 2);
    assert_eq!(a.resolve(copied).unwrap(), 2);
    fail(b.resolve(position), ErrorCode::ContractMismatch);
    fail(a.position(4), ErrorCode::InternalInvariantViolation);
    fail(a.position(u64::MAX), ErrorCode::InternalInvariantViolation);
    assert!(core::mem::size_of::<Domain<Item>>() > 0);
    let moved = a;
    assert_eq!(moved.resolve(moved.position(3).unwrap()).unwrap(), 3);
}

#[test]
fn ranges_exact_maximum_and_empty_end_without_overflow() {
    let d = Domain::<Item>::new(u64::MAX);
    let whole = d.range(0, u64::MAX).unwrap();
    let tail = whole.subrange(u64::MAX - 1, 1).unwrap();
    assert_eq!(d.resolve(tail.relative_position(0).unwrap()).unwrap(), u64::MAX - 1);
    let (left,right) = whole.split_at(u64::MAX-1).unwrap();
    assert_eq!(left.len(), u64::MAX-1);
    assert_eq!(right.offset(), u64::MAX-1);
    assert_eq!(right.len(), 1);
    let empty = d.range(u64::MAX, 0).unwrap();
    assert!(empty.is_empty());
    fail(empty.relative_position(0), ErrorCode::InternalInvariantViolation);
    fail(d.range(u64::MAX, 1), ErrorCode::InternalInvariantViolation);
    fail(d.range(2, u64::MAX), ErrorCode::InternalInvariantViolation);
    fail(whole.subrange(u64::MAX, 1), ErrorCode::InternalInvariantViolation);
    let zero = Domain::<Item>::new(0);
    assert!(zero.range(0,0).unwrap().split_at(0).unwrap().0.is_empty());
    fail(zero.position(0), ErrorCode::InternalInvariantViolation);
}

#[test]
fn domain_marks_complete_domain_foreign_failures_and_dirty_retry() {
    let d = Domain::<Item>::new(9);
    let other = Domain::<Item>::new(9);
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let dirty = DomainMarks::<_,Producer,Dirty>::prepare(&d,owner.loan()).ok().unwrap();
    let state = CancellationState::new(); state.request_cancel();
    let (error, dirty) = match dirty.reset(state.token()) { Err(value) => value, Ok(_) => panic!("取消不得Ready") };
    assert_eq!(error.code,ErrorCode::Cancelled);
    let mut ready = dirty.reset(CancellationToken::empty()).ok().unwrap();
    fail(ready.mark(other.position(0).unwrap()),ErrorCode::ContractMismatch);
    fail(ready.test(other.position(0).unwrap()),ErrorCode::ContractMismatch);
    assert!(!ready.test(d.position(0).unwrap()).unwrap());
    for i in 0..9 { assert_eq!(ready.mark(d.position(i).unwrap()).unwrap(),MarkOutcome::FirstMarked); }
    assert_eq!(ready.mark(d.position(8).unwrap()).unwrap(),MarkOutcome::AlreadyMarked);
    assert!(ready.all_marked(CancellationToken::empty()).unwrap());
    fail(ready.all_marked(state.token()),ErrorCode::Cancelled);
    assert!(ready.test(d.position(8).unwrap()).unwrap());
    let fresh = ready.reset(CancellationToken::empty()).ok().unwrap();
    assert!(!fresh.test(d.position(8).unwrap()).unwrap());
    core::mem::forget(fresh);
    assert_eq!(owner.len(),2);
    let checker = DomainMarks::<_,Checker,Dirty>::prepare(&d,owner.loan()).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    assert!(!checker.all_marked(CancellationToken::empty()).unwrap());
    drop(checker);
    owner.loan().truncate(1).unwrap();
    let huge = Domain::<Item>::new(u64::MAX);
    let (error, loan) = match DomainMarks::<_,Producer,Dirty>::prepare(&huge,owner.loan()) { Err(value) => value, Ok(_) => panic!("容量必须失败") };
    assert_eq!(error.code,ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(loan.len(),1);
    assert_eq!(loan.read(0).unwrap(),0);
}

#[test]
fn frontier_rejects_foreign_even_full_and_active_item_only_borrows_domain() {
    let d = Domain::<Item>::new(3);
    let foreign = Domain::<Item>::new(3);
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut frontier = Frontier::<_,Producer>::prepare(&d,owner.loan()).ok().unwrap();
    frontier.push(d.position(0).unwrap()).unwrap();
    frontier.push(d.position(1).unwrap()).unwrap();
    fail(frontier.push(foreign.position(2).unwrap()),ErrorCode::ContractMismatch);
    fail(frontier.push(d.position(2).unwrap()),ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(frontier.len(),2);
    let active = frontier.pop().unwrap().unwrap();
    frontier.abandon().unwrap();
    assert!(frontier.is_empty());
    assert_eq!(frontier.capacity(),2);
    drop(frontier);
    assert_eq!(owner.len(),0);
    assert_eq!(d.resolve(active).unwrap(),1);
    let mut frontier = Frontier::<_,Producer>::prepare(&d,owner.loan()).ok().unwrap();
    frontier.push(active).unwrap();
    assert_eq!(frontier.pop().unwrap().unwrap().index(),1);
    assert!(frontier.pop().unwrap().is_none());
}
