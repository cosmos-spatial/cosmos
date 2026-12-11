//! crate外const消费六字段，只读费用不获得位图、Ready或准入权限。

use cosmos_index::{U8BitmapCheckSupportCosts,u8_bitmap_check_support_costs};

const SUPPORT: U8BitmapCheckSupportCosts = match u8_bitmap_check_support_costs() {
    Some(costs) => costs,
    None => panic!("本机u8支持费用应可表示"),
};
const FIELDS: [u64;6] = [SUPPORT.bytes,SUPPORT.prepare,SUPPORT.reset,SUPPORT.mark,SUPPORT.layout,SUPPORT.two_buffer_cost_query];

#[test]
fn external_const_consumer_reads_all_six_bitmap_support_fields() {
    assert!(FIELDS.into_iter().all(|value|value > 0));
    std::println!("crate外const位图支持六字段={FIELDS:?}");
}
