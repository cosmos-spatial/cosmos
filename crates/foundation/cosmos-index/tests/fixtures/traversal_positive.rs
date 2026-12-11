use core::marker::PhantomData;
use cosmos_foundation::CancellationToken;
use cosmos_index::Domain;
use cosmos_memory::{Bitmap, BufferLayout, OwnedBuffer, write_window};

// 与反例相同函数类型转换在协变容器中确实成立，证明反例可杀死错误标记。
struct Covariant<K>(PhantomData<K>);
fn covariance_positive(domain: Covariant<fn(&())>) -> Covariant<fn(&'static ())> { domain }
fn same_kind(domain: Domain<fn(&())>) -> Domain<fn(&())> { domain }

fn main() {
    let domain = Domain::<u8>::new(2);
    let position = domain.position(0).unwrap();
    assert_eq!(domain.resolve(position).unwrap(),0);
    let moved = domain;
    assert_eq!(moved.len(),2);
    let _ = same_kind(Domain::new(0));
    let _ = covariance_positive(Covariant(PhantomData));
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let dirty = Bitmap::prepare(owner.loan(),1).ok().unwrap();
    let mut ready = dirty.reset(CancellationToken::empty()).ok().unwrap();
    ready.mark(0).unwrap(); assert!(ready.test(0).unwrap());
    let mut values = [1u64,2];
    let child = write_window(&mut values,0,1).unwrap();
    child[0] = 3;
    values[1] = 9;
    assert_eq!(values,[3,9]);
}
