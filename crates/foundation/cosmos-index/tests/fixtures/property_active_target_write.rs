//! 活跃迁移结果借输出loan，禁止再次写入。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,U64KeySource,migrate_u64_property};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let source = U64KeySource::<u8>::new(&[7,11]).unwrap(); let property = source.scalar_property();
    let new = Domain::new(2); let layout = BufferLayout::for_capacity(2).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut target_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan();
    let map = property.permutation(&new,&[1,0],&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let target = migrate_u64_property(&property,&new,&map,&mut output,CancellationToken::empty()).unwrap();
    output.append(99).unwrap();
    assert_eq!(target.read(new.position(0).unwrap()).unwrap(),11);
}
