//! OwnedBuffer 取得 Loan 的固定控制链；私有 Raw 布局在所属模块内核算。

use core::alloc::Layout;
use core::mem::{MaybeUninit, size_of};
use core::ptr::NonNull;

use crate::{BufferElement, Building, LoanBuffer, OwnedBuffer};
use crate::raw::RawAllocation;

const fn size<T>() -> Option<u64> {
    let value = size_of::<T>();
    if usize::BITS > u64::BITS && value > u64::MAX as usize { None } else { Some(value as u64) }
}

const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
    let mut total = 0_u64;
    let mut index = 0;
    while index < terms.len() {
        let (count, value) = terms[index];
        let value = match value { Some(value) => value, None => return None };
        let value = match value.checked_mul(count) { Some(value) => value, None => return None };
        total = match total.checked_add(value) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}

const fn maximum(values: &[Option<u64>]) -> Option<u64> {
    let mut result = 0;
    let mut index = 0;
    while index < values.len() {
        let value = match values[index] { Some(value) => value, None => return None };
        if value > result { result = value; }
        index += 1;
    }
    Some(result)
}

const fn layout_size() -> Option<u64> {
    sum(&[(1, size::<&Layout>()), (1, size::<usize>())])
}

const fn raw_capacity<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<&RawAllocation<T>>()), (3, size::<usize>()),
        (1, maximum(&[layout_size(), size::<usize>()])),
    ])
}

const fn as_ptr<T: BufferElement>() -> Option<u64> {
    sum(&[(1, size::<NonNull<MaybeUninit<T>>>()), (1, size::<*mut MaybeUninit<T>>())])
}

const fn from_parts<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<*mut MaybeUninit<T>>()), (1, size::<usize>()),
        (1, size::<&mut [MaybeUninit<T>]>()),
    ])
}

const fn raw_storage<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<&mut RawAllocation<T>>()), (1, size::<*mut MaybeUninit<T>>()),
        (1, size::<usize>()), (1, size::<&mut [MaybeUninit<T>]>()),
        (1, maximum(&[as_ptr::<T>(), raw_capacity::<T>(), from_parts::<T>()])),
    ])
}

const fn loan_new<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<&mut [MaybeUninit<T>]>()), (1, size::<&mut usize>()),
        (1, size::<LoanBuffer<'_, T>>()),
    ])
}

/// OwnedBuffer::loan 的完整具名控制覆盖，必须在消费者的 const 中求值。
///
/// 前件：T 属于封闭 BufferElement 域；实际借用另须满足 owner 存活和排他性。
/// 本值覆盖 Raw.storage_mut、capacity、NonNull.as_ptr、切片形成及 Loan.new
/// 的完整参数、保留切片/长度引用和返回；串行子链取最大，父帧相加。
/// 所有尺寸转换、常数乘积及和受检，不可表示返回 None，最大值不吞掉 None。
/// 时间和额外空间 O(1)，无申请、回调或共享状态；不建立 Loan 或改变所有权。
/// const 并不禁止语法上的运行期调用；运行期调用本查询的成本不在此覆盖内。
/// 消费者保留对象、返回后的 Loan、动态块及完整机器栈/spill、平台成本另计。
pub const fn owned_loan_control_cost<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<&mut OwnedBuffer<T, Building>>()),
        (1, size::<&mut [MaybeUninit<T>]>()), (1, size::<&mut usize>()),
        (1, size::<LoanBuffer<'_, T>>()),
        (1, maximum(&[raw_storage::<T>(), loan_new::<T>()])),
    ])
}

#[cfg(test)]
#[path = "owned_loan_cost_contract.rs"]
mod contract;
