//! 同一存储不能同时提供只读源值与独占输出。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,U64KeySource,migrate_u64_property};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let layout = BufferLayout::for_capacity(2).unwrap();
    let mut target_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut output = target_owner.loan();
    output.append(7).unwrap(); output.append(11).unwrap();
    let source = U64KeySource::<u8>::new(output.as_slice()).unwrap(); let property = source.scalar_property();
    let new = Domain::new(2);
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut inverse = inverse_owner.loan();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let map = property.permutation(&new,&[1,0],&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let target = migrate_u64_property(&property,&new,&map,&mut output,CancellationToken::empty()).unwrap();
    assert_eq!(target.len(),2);
}
