use super::frames as h;
use crate::cost::arithmetic::sum;

/// 非递归操作的十四父帧各一份保守和；循环不乘次数，旧子链G另计。
pub(super) const fn complete_parent() -> Option<u64> {
    sum(&[(1,h::full_construct()),(1,h::partial_construct()),(1,h::presence_step()),
        (1,h::presence_read()),(1,h::u8_len()),(1,h::u8_get()),(1,h::source_pair()),
        (1,h::full_check_source()),(1,h::partial_check_source()),(1,h::full_len()),
        (1,h::partial_len()),(1,h::full_read()),(1,h::partial_read()),(1,h::query())])
}
