//! 同依赖正例：视图结束后工作槽可复用，提取的位置只继续借source。
use cosmos_foundation::CancellationToken;
use cosmos_index::{U64KeySource, stable_sort};
use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let source = U64KeySource::<u8>::new(&[2,1]).unwrap();
    let layout = BufferLayout::for_capacity(2).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan();
    let position = {
        let mut q = q_owner.loan();
        let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
        assert_eq!(sorted.equal_range(1,CancellationToken::empty()).unwrap(),0..1);
        sorted.source_at(0).unwrap()
    };
    p.truncate(0).unwrap();
    p.append(99).unwrap();
    q_owner.loan().truncate(0).unwrap();
    assert_eq!(source.read(position).unwrap(),1);
    let moved = source;
    assert_eq!(moved.len(),2);
}
