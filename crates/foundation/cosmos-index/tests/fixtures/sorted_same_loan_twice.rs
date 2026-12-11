//! 编译拒绝：同一loan不能同时提供两个独占归并工作槽。
use cosmos_foundation::CancellationToken;
use cosmos_index::{U64KeySource, stable_sort};
use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let source = U64KeySource::<u8>::new(&[2,1]).unwrap();
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut loan = owner.loan();
    let sorted = stable_sort(&source,&mut loan,&mut loan,CancellationToken::empty()).unwrap();
    assert_eq!(sorted.len(),2);
}
