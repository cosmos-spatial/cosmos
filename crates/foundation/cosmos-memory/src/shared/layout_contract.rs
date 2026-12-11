//! 原共享测试的纯布局/attach独立参考，便于直接回归而不执行申请和计数矩阵。

use core::{mem::size_of, sync::atomic::AtomicUsize};
use super::{SharedControlLayout, inner::SharedInner, shared_attach_control_cost};

pub(super) fn check_all_element_types() {
    fn check<T: crate::BufferElement>() {
        let layout = SharedControlLayout::<T>::for_type().unwrap();
        assert_eq!(layout.allocation_bytes() as u128, size_of::<SharedInner<T>>() as u128);
        let oracle = 2*(size_of::<SharedInner<T>>() as u128)+2*(size_of::<AtomicUsize>() as u128);
        assert_eq!(shared_attach_control_cost::<T>().unwrap() as u128, oracle);
        std::println!("SharedInner={} Cattach={oracle}", size_of::<SharedInner<T>>());
    }
    check::<u8>(); check::<u32>(); check::<u64>();
}

#[test]
fn layout_attach_cost_matches_real_private_types() {
    check_all_element_types();
}
