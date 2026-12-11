//! 只供本成本组件 const 求值的受检组合，不形成运行期费用服务。

use core::mem::size_of;

pub(super) const fn size<T>() -> Option<u64> {
    let value = size_of::<T>();
    if usize::BITS > u64::BITS && value > u64::MAX as usize { None } else { Some(value as u64) }
}

pub(super) const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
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

pub(super) const fn maximum(values: &[Option<u64>]) -> Option<u64> {
    let mut result = 0;
    let mut index = 0;
    while index < values.len() {
        let value = match values[index] { Some(value) => value, None => return None };
        if value > result { result = value; }
        index += 1;
    }
    Some(result)
}
