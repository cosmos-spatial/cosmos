//! 视图结束后工作存储可复用；返回位置只借各自所属Domain。
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,U64KeySource,check_permutation,stable_sort};
use cosmos_memory::{BufferLayout,OwnedBuffer};
fn main() {
    let old = Domain::<u8>::new(3); let new = Domain::<u8>::new(3);
    let mut order = [2,0,1];
    let layout = BufferLayout::for_capacity(3).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut inverse = inverse_owner.loan();
    let (old_position,new_position) = {
        let view = check_permutation(&old,&new,&order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        (view.to_old(new.position(0).unwrap()).unwrap(),view.to_new(old.position(0).unwrap()).unwrap())
    };
    order[0] = 99; inverse.truncate(0).unwrap(); inverse.append(88).unwrap();
    marks_owner.loan().truncate(0).unwrap();
    assert_eq!(old.resolve(old_position).unwrap(),2);
    assert_eq!(new.resolve(new_position).unwrap(),1);
    let moved_old = old; let moved_new = new;
    assert_eq!(moved_old.len(),3); assert_eq!(moved_new.len(),3); assert_eq!(order[0],99);

    let source = U64KeySource::<u8>::new(&[2,0,1]).unwrap();
    let new = Domain::<u8>::new(3);
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan();
    let old_position = {
        let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
        let view = sorted.permutation(&new,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        view.to_old(new.position(0).unwrap()).unwrap()
    };
    p.truncate(0).unwrap(); q.truncate(0).unwrap(); inverse.truncate(0).unwrap();
    let moved_new = new;
    assert_eq!(source.read(old_position).unwrap(),0);
    assert_eq!(moved_new.len(),3);
    let new_position = {
        let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
        let view = sorted.permutation(&moved_new,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        view.to_new(source.position(0).unwrap()).unwrap()
    };
    let moved_source = source;
    assert_eq!(moved_new.resolve(new_position).unwrap(),2);
    assert_eq!(moved_source.len(),3);
}
