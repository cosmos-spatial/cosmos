//! 从原混合资源测试提取的共享读取业务报价唯一独立参考，不申请或释放存储。

use core::{alloc::Layout,mem::MaybeUninit,ops::RangeTo,ptr::NonNull};
use crate::{BufferElement,Frozen,OwnedBuffer,raw::RawAllocation};
use super::{SharedBuffer,SharedControlLayout,UniqueShared,inner::SharedInner,shared_query_control_cost};

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

#[test]
fn independent_u128_original_shared_read_business_quote_is_preserved() {
    fn check<T: BufferElement>() {
        let expected = 4*s::<&SharedBuffer<T>>()+4*s::<&UniqueShared<T>>()+3*s::<&SharedInner<T>>()
            +2*s::<&OwnedBuffer<T,Frozen>>()+4*s::<&RawAllocation<T>>()
            +2*s::<&SharedControlLayout<T>>()+2*s::<&Layout>()+2*s::<&NonNull<SharedInner<T>>>()
            +6*s::<&[MaybeUninit<T>]>()+6*s::<&[T]>()+2*s::<RangeTo<usize>>()
            +8*s::<u64>()+6*s::<usize>()+3*s::<bool>();
        assert_eq!(u128::from(shared_query_control_cost::<T>().unwrap()),expected);
        std::println!("原共享业务报价<{}>={expected}",core::any::type_name::<T>());
    }
    check::<u8>();check::<u32>();check::<u64>();
}
