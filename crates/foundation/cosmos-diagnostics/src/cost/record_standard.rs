//! Rust1.99.1的u8受检访问/加减/范围链；出处为形成器准备稿§5.2～5.3。
//! intrinsic终点只计明确参数/返回，不把机器栈、ABI/spill或平台内部成本当零。
//! 最终安全索引只覆盖成功链，失败冷链由form::valid_prefix全域不变量排除。

use super::arithmetic::{frame, size as s};
type U = usize;
type S = &'static [u8];
type M = &'static mut [u8];
type P = *const [u8];
type p = *const u8;

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_intrinsic() -> Option<u64> {
    frame(&[(1, s::<S>()), (1, s::<U>()), (1, s::<&u8>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_index_body() -> Option<u64> {
    frame(&[(2, s::<U>()), (1, s::<S>()), (1, s::<bool>()), (1, s::<&u8>()), (1, s::<Option<&u8>>())],
        &[super::standard::len(), get_intrinsic()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_index() -> Option<u64> {
    frame(&[(1, s::<S>()), (1, s::<U>()), (1, s::<Option<&u8>>())],
        &[get_index_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_mut_intrinsic() -> Option<u64> {
    frame(&[(1, s::<M>()), (1, s::<U>()), (1, s::<&mut u8>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_mut_body() -> Option<u64> {
    frame(&[(2, s::<U>()), (1, s::<M>()), (1, s::<S>()), (1, s::<bool>()), (1, s::<&mut u8>()), (1, s::<Option<&mut u8>>())],
        &[super::standard::len(), get_mut_intrinsic()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn get_mut() -> Option<u64> {
    frame(&[(1, s::<M>()), (1, s::<U>()), (1, s::<Option<&mut u8>>())],
        &[get_mut_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn add_intrinsic() -> Option<u64> {
    frame(&[(2, s::<U>()), (1, s::<(U,bool)>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn unchecked() -> Option<u64> {
    frame(&[(3, s::<U>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn unlikely() -> Option<u64> {
    frame(&[(2, s::<bool>())],
        &[s::<()>()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn checked_add() -> Option<u64> {
    frame(&[(3, s::<U>()), (1, s::<(U,bool)>()), (2, s::<bool>()), (1, s::<Option<U>>())],
        &[add_intrinsic(), unlikely(), unchecked()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn checked_sub() -> Option<u64> {
    frame(&[(3, s::<U>()), (1, s::<bool>()), (1, s::<Option<U>>())],
        &[unchecked()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn offset() -> Option<u64> {
    frame(&[(2, s::<p>()), (1, s::<U>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn aggregate() -> Option<u64> {
    frame(&[(1, s::<p>()), (1, s::<U>()), (1, s::<P>())],
        &[])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn offset_len() -> Option<u64> {
    frame(&[(2, s::<P>()), (2, s::<U>()), (2, s::<p>())],
        &[offset(), aggregate()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_get_body() -> Option<u64> {
    frame(&[(1, s::<core::ops::Range<U>>()), (2, s::<S>()), (1, s::<Option<U>>()), (2, s::<U>()), (2, s::<bool>()), (2, s::<P>()), (1, s::<Option<S>>())],
        &[checked_sub(), super::standard::len(), offset_len()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_get() -> Option<u64> {
    frame(&[(1, s::<S>()), (1, s::<core::ops::Range<U>>()), (1, s::<Option<S>>())],
        &[range_get_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_to_get_body() -> Option<u64> {
    frame(&[(1, s::<core::ops::RangeTo<U>>()), (1, s::<S>()), (1, s::<core::ops::Range<U>>()), (1, s::<Option<S>>())],
        &[range_get_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_to_get() -> Option<u64> {
    frame(&[(1, s::<S>()), (1, s::<core::ops::RangeTo<U>>()), (1, s::<Option<S>>())],
        &[range_to_get_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_index_body() -> Option<u64> {
    frame(&[(1, s::<core::ops::Range<U>>()), (3, s::<S>()), (1, s::<Option<U>>()), (2, s::<U>()), (2, s::<bool>()), (2, s::<P>())],
        &[checked_sub(), super::standard::len(), offset_len()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_to_index_body() -> Option<u64> {
    frame(&[(1, s::<core::ops::RangeTo<U>>()), (2, s::<S>()), (1, s::<core::ops::Range<U>>())],
        &[range_index_body()])
}

/// 对应具名标准节点的完整H及全部直接子链，只在const内消费。
pub(crate) const fn range_to_index() -> Option<u64> {
    frame(&[(2, s::<S>()), (1, s::<core::ops::RangeTo<U>>())],
        &[range_to_index_body()])
}
