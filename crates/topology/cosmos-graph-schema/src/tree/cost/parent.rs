use super::{frames as h, arithmetic::sum};

/// 全部新帧各一份保守覆盖每条非递归活动链，旧子链另在查询时取串行峰值。
pub(super) const fn complete_parent<K>() -> Option<u64> {
    sum(&[(1,h::layout_new()),(1,h::layout_node_count()),(1,h::layout_element_count()),
        (1,h::layout_allocation()),(1,h::view_new::<K>()),(1,h::view_node_count::<K>()),
        (1,h::check_source::<K>()),(1,h::ptr_eq::<K>()),(1,h::read_column::<K>()),
        (1,h::left_or_source_value::<K>()),(1,h::right_value::<K>()),(1,h::query())])
}
