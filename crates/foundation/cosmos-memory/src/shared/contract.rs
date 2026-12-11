use core::cell::Cell;
use core::sync::atomic::{AtomicUsize, Ordering};
use cosmos_foundation::{ErrorCode, Result};
use crate::{BufferLayout, Frozen, OwnedBuffer, raw};
use super::{PreparedControl, SharedBuffer, SharedControlLayout, count};

std::thread_local! {
    // 线程内观察，不与其他测试竞争，不增加生产SharedInner字段或回调。
    static CONTROL: Cell<(u64,u64,u64)> = const { Cell::new((0,0,0)) };
}

pub(super) fn count_control_allocate() {
    CONTROL.with(|counts| { let (a,d,p) = counts.get(); counts.set((a+1,d,p)); });
}
pub(super) fn count_control_release() {
    CONTROL.with(|counts| { let (a,d,_) = counts.get(); counts.set((a,d+1,raw::counts().1)); });
}
fn control_counts() -> (u64,u64,u64) { CONTROL.with(Cell::get) }

fn frozen() -> OwnedBuffer<u32, Frozen> {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(4).unwrap()).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    match owner.freeze(2) { Ok(owner) => owner, Err(_) => panic!("两元素应封存") }
}

fn failure<T>(result: Result<T>, expected: ErrorCode) {
    match result { Err(error) => assert_eq!(error.code, expected), Ok(_) => panic!("应失败") }
}

#[test]
fn layout_attach_cost_and_control_null_match_real_private_types() {
    super::layout_contract::check_all_element_types();
    let before = control_counts();
    failure(PreparedControl::<u32>::settle_system_result(SharedControlLayout::for_type().unwrap(), core::ptr::null_mut()), ErrorCode::AllocationFailed);
    assert_eq!(control_counts(), before);
    {
        let _prepared = PreparedControl::<u32>::try_allocate(SharedControlLayout::for_type().unwrap()).unwrap();
        assert_eq!(control_counts().0, before.0+1);
    }
    assert_eq!(control_counts().1, before.1+1);
}

#[test]
fn unique_drop_returns_payload_before_control_exactly_once() {
    let payload_before = raw::counts(); let control_before = control_counts();
    let unique = PreparedControl::try_allocate(SharedControlLayout::for_type().unwrap()).unwrap().attach(frozen());
    assert_eq!(unique.as_slice(), &[11,22]); assert_eq!(unique.len(), 2); assert!(!unique.is_empty());
    assert_eq!(unique.capacity(), 4); assert_eq!(unique.payload_allocation_bytes(), 16);
    assert_eq!(unique.allocation_bytes(), unique.payload_allocation_bytes()+unique.control_allocation_bytes());
    drop(unique);
    assert_eq!(raw::counts(), (payload_before.0+1,payload_before.1+1));
    assert_eq!(control_counts().0, control_before.0+1);
    assert_eq!(control_counts().1, control_before.1+1);
    assert_eq!(control_counts().2, payload_before.1+1);
    let payload_before = raw::counts(); let control_before = control_counts();
    let empty = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(0).unwrap()).unwrap();
    let empty = match empty.freeze(0) { Ok(owner)=>owner,Err(_)=>panic!("空应封存") };
    let unique = PreparedControl::try_allocate(SharedControlLayout::for_type().unwrap()).unwrap().attach(empty);
    assert_eq!(unique.payload_allocation_bytes(),0); assert!(unique.as_slice().is_empty());
    drop(unique);
    assert_eq!(raw::counts(),payload_before);
    assert_eq!(control_counts().0,control_before.0+1); assert_eq!(control_counts().1,control_before.1+1);
}

#[test]
fn final_clone_outlives_creator_and_last_other_thread_returns_both_once() {
    fn create() -> SharedBuffer<u32> {
        PreparedControl::try_allocate(SharedControlLayout::for_type().unwrap()).unwrap().attach(frozen()).into_shared()
    }
    let payload_before = raw::counts(); let control_before = control_counts();
    let original = create();
    let middle = original.try_clone().unwrap();
    let last = middle.try_clone().unwrap();
    assert_eq!(original.as_slice(), &[11,22]); assert_eq!(original.capacity(), 4);
    assert_eq!(last.allocation_bytes(), 16+last.control_allocation_bytes());
    let ranges = last.borrowed_allocation_ranges().unwrap();
    assert_eq!(ranges, original.borrowed_allocation_ranges().unwrap());
    let [[lo,hi],[start,end]] = ranges;
    assert_eq!(lo, last.as_slice().as_ptr().addr());
    assert_eq!(hi-lo, 16);
    assert_eq!(start, last.pointer.addr().get());
    assert_eq!((end-start) as u64, last.control_allocation_bytes());
    drop(original); drop(middle);
    assert_eq!(raw::counts().1, payload_before.1);
    assert_eq!(control_counts().1, control_before.1);
    std::thread::spawn(move || {
        let payload_before = raw::counts(); let control_before = control_counts();
        assert_eq!(last.as_slice(), &[11,22]); assert_eq!(last.len(), 2); assert!(!last.is_empty());
        assert_eq!(last.payload_allocation_bytes(), 16);
        drop(last);
        assert_eq!(raw::counts(), (payload_before.0,payload_before.1+1));
        assert_eq!(control_counts().0, control_before.0);
        assert_eq!(control_counts().1, control_before.1+1);
        assert_eq!(control_counts().2, payload_before.1+1);
    }).join().unwrap();
    assert_eq!(raw::counts().0, payload_before.0+1);
    assert_eq!(control_counts().0, control_before.0+1);
}

#[test]
fn count_capacity_failure_preserves_and_failed_cas_reuses_observed_value() {
    // 独立Atomic，仅测数值步进，绝不改实际SharedInner的strong或伪造handle。
    let strong = AtomicUsize::new(2); let mut current = 2;
    failure(count::increment_step(&strong,&mut current,2), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(strong.load(Ordering::Relaxed), 2); assert_eq!(current, 2);
    current = 1;
    assert!(!count::increment_step(&strong,&mut current,4).unwrap());
    assert_eq!(current, 2); assert_eq!(strong.load(Ordering::Relaxed), 2);
    while !count::increment_step(&strong,&mut current,4).unwrap() {}
    assert_eq!(strong.load(Ordering::Relaxed), 3);
    let boundary = AtomicUsize::new(count::MAX_SHARED-1); let mut current = count::MAX_SHARED-1;
    while !count::increment_step(&boundary,&mut current,count::MAX_SHARED).unwrap() {}
    current = boundary.load(Ordering::Relaxed);
    failure(count::increment_step(&boundary,&mut current,count::MAX_SHARED), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(boundary.load(Ordering::Relaxed), count::MAX_SHARED);
}
