//! attach查询和控制布局的新合同；既有叶式由原逐节点独立参考提供依据。

use crate::BufferElement;
use super::super::{attach_query, control_layout, leaves};

mod reference;
mod checked;

#[test]
fn independent_u128_attach_and_layout_planning_frames_match_complete_types() {
    const ATTACH: Option<u64> = attach_query::shared_attach_query_planning_control_cost();
    fn check<T: BufferElement>() {
        let expected = reference::build::<T>();
        let input = control_layout::inputs::<T>();
        let leaf = leaves::compute();
        let attach_input = attach_query::inputs(&leaf);
        assert_eq!(ATTACH.map(u128::from), Some(expected.attach));
        assert_eq!(attach_query::aggregate(attach_input).map(u128::from), Some(expected.attach));
        assert_eq!(input.for_type_children[0].map(u128::from), Some(expected.layout_new));
        assert_eq!(input.for_type_children[1].map(u128::from), Some(expected.layout_size));
        assert_eq!(control_layout::for_type(&input).map(u128::from), Some(expected.for_type));
        assert_eq!(control_layout::allocation_bytes(&input).map(u128::from), Some(expected.allocation_bytes));
        assert_eq!(control_layout::aggregate(input).map(u128::from), Some(expected.layout));
        let layout = const { control_layout::shared_control_layout_control_cost::<T>() };
        assert_eq!(layout.map(u128::from), Some(expected.layout));
        std::println!(
            "shared_planning<{}> attach={} layout.new={} layout.size={} for_type={} allocation_bytes={} layout={}",
            core::any::type_name::<T>(), expected.attach, expected.layout_new, expected.layout_size,
            expected.for_type, expected.allocation_bytes, expected.layout,
        );
    }
    check::<u8>(); check::<u32>(); check::<u64>();
}
