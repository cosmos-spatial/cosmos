//! 编译拒绝：视图后续仍被使用时，不允许移动实际来源对象。
use cosmos_foundation::CancellationToken;
use cosmos_index::{U64KeySource, stable_sort};
use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let source = U64KeySource::<u8>::new(&[2,1]).unwrap();
    let layout = BufferLayout::for_capacity(2).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    let moved = source;
    assert_eq!(sorted.len(),2);
    assert_eq!(moved.len(),2);
}
