//! 适配视图仍借真实source内的旧域，禁止移动source。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,U64KeySource,stable_sort};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let source = U64KeySource::<u8>::new(&[2,0,1]).unwrap(); let new = Domain::<u8>::new(3);
    let layout = BufferLayout::for_capacity(3).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut inverse = inverse_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    let view = sorted.permutation(&new,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let moved = source;
    assert_eq!(view.len(),moved.len());
}
