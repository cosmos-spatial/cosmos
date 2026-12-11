//! 同一loan不能同时作为只读p与可写inverse。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let old = Domain::<u8>::new(3); let new = Domain::<u8>::new(3);
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut loan = owner.loan(); loan.append(0).unwrap(); loan.append(1).unwrap(); loan.append(2).unwrap();
    let view = check_permutation(&old,&new,loan.as_slice(),&mut loan,marks_owner.loan(),CancellationToken::empty()).unwrap();
    assert_eq!(view.len(),3);
}
