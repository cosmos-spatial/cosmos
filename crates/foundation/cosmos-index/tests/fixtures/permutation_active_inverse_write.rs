//! 活跃映射禁止重新独占借用逆表。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let old = Domain::<u8>::new(3); let new = Domain::<u8>::new(3);
    let p = [2,0,1];
    let mut inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut inverse = inverse_owner.loan();
    let view = check_permutation(&old,&new,&p,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    inverse.truncate(0).unwrap();
    assert_eq!(view.len(),3);
}
