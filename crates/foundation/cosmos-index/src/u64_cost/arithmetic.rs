//! 仅供编译期控制公式使用的受检算术；不在运行期建立成本项表。

pub(crate) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

pub(crate) const fn add(left: u64, right: u64) -> Option<u64> { left.checked_add(right) }
pub(crate) const fn multiply(value: u64, count: u64) -> Option<u64> { value.checked_mul(count) }

macro_rules! take_cost {
    ($expression:expr) => { match $expression { Some(value) => value, None => return None } };
}
macro_rules! bytes {
    ($type:ty) => { take_cost!($crate::u64_cost::arithmetic::size::<$type>()) };
}
macro_rules! copies {
    ($count:expr, $type:ty) => { take_cost!($crate::u64_cost::arithmetic::multiply(bytes!($type), $count)) };
}
macro_rules! total {
    ($($term:expr),* $(,)?) => {{
        let mut sum = 0u64;
        $(sum = take_cost!($crate::u64_cost::arithmetic::add(sum, $term));)*
        sum
    }};
}
macro_rules! largest {
    ($first:expr $(, $rest:expr)* $(,)?) => {{
        let mut peak = $first;
        $(let candidate = $rest; if candidate > peak { peak = candidate; })*
        peak
    }};
}

#[cfg(test)]
mod contract {
    #[test]
    fn checked_const_add_and_multiply_preserve_max_and_reject_overflow() {
        assert_eq!(super::add(u64::MAX,0),Some(u64::MAX));
        assert_eq!(super::add(u64::MAX,1),None);
        assert_eq!(super::multiply(u64::MAX,1),Some(u64::MAX));
        assert_eq!(super::multiply(u64::MAX,2),None);
        const fn propagation() -> Option<u64> { Some(total!(1, take_cost!(super::multiply(u64::MAX,2)))) }
        assert_eq!(propagation(),None);
    }
}
