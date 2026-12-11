//! 迁移结果只借实际新域和输出；旧源、排列及其表结束后仍可读取。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,U64KeySource,migrate_u64_property};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let new = Domain::<u8>::new(4); let layout = BufferLayout::for_capacity(4).unwrap();
    let mut target_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut output = target_owner.loan();
    let target = {
        let values = [0,7,u64::MAX,11]; let order = [2,0,3,1];
        let source = U64KeySource::<u8>::new(&values).unwrap(); let property = source.scalar_property();
        // 合法只读别名保持可读，不能借此开放任意domain+slice工厂。
        assert_eq!(source.read(property.position(1).unwrap()).unwrap(),values[1]);
        let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut inverse = inverse_owner.loan();
        let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
        let map = property.permutation(&new,&order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        migrate_u64_property(&property,&new,&map,&mut output,CancellationToken::empty()).unwrap()
    };
    let expected = [u64::MAX,0,11,7];
    for j in 0..4 { assert_eq!(target.read(new.position(j).unwrap()).unwrap(),expected[j as usize]); }
    let position = target.position(2).unwrap();
    drop(target);
    output.truncate(0).unwrap(); output.append(99).unwrap();
    assert_eq!(new.resolve(position).unwrap(),2);
    drop(output);
    let moved_owner = target_owner; let moved_domain = new;
    assert_eq!(moved_owner.read(0).unwrap(),99); assert_eq!(moved_domain.len(),4);
}
