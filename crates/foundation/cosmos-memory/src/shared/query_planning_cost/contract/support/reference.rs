//! 独立u128重建新执行帧，不调用生产inputs、aggregate或新报价函数。

use core::{alloc::Layout, marker::PhantomData, mem::size_of};
use cosmos_foundation::{Error, Result};
use crate::{BufferElement, SharedControlLayout};

pub(super) struct Costs {
    pub attach: u128,
    pub layout_new: u128,
    pub layout_size: u128,
    pub for_type: u128,
    pub allocation_bytes: u128,
    pub layout: u128,
}

fn s<T>() -> u128 { size_of::<T>() as u128 }

fn total(slots: &[u128], children: &[u128]) -> u128 {
    let held = slots.iter().copied().try_fold(0_u128, u128::checked_add).unwrap();
    held.checked_add(children.iter().copied().max().unwrap_or(0)).unwrap()
}

pub(super) fn build<T: BufferElement>() -> Costs {
    // 旧叶式参考单独逐节点验过；这里只引用其独立结果，不复制旧公式。
    let old = super::super::reference::build();
    fn capacity_function_item_marker() {}
    let function_item = core::mem::size_of_val(&capacity_function_item_marker) as u128;
    let attach = total(&[
        s::<usize>(), s::<usize>(),
        s::<Option<u64>>(), s::<Option<u64>>(), s::<Option<u64>>(), s::<Option<u64>>(), s::<Option<u64>>(),
        s::<Result<u64>>(), s::<Result<u64>>(), s::<Result<u64>>(), s::<Result<u64>>(), s::<Result<u64>>(),
        s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(),
        function_item, function_item, function_item, function_item, function_item,
        s::<Result<u64>>(), s::<Error>(),
    ], &[old["size"], old["base_mul"], old["base_add"], old["ok_or_else"]]);
    let layout_new = s::<Layout>();
    let layout_size = s::<&Layout>() + s::<usize>();
    let for_type = total(&[
        s::<Layout>(), s::<&Layout>(), s::<usize>(), s::<Option<u64>>(), s::<Result<u64>>(),
        s::<u64>(), s::<SharedControlLayout<T>>(), s::<PhantomData<T>>(),
        s::<Result<SharedControlLayout<T>>>(), s::<Error>(), function_item,
    ], &[layout_new, layout_size, old["size"], old["ok_or_else"]]);
    let allocation_bytes = total(&[
        s::<&SharedControlLayout<T>>(), s::<&Layout>(), s::<usize>(), s::<u64>(), s::<u64>(),
    ], &[layout_size]);
    let layout = for_type.max(allocation_bytes);
    Costs { attach, layout_new, layout_size, for_type, allocation_bytes, layout }
}
