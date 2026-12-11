//! 真实 crate 外 const 消费：只读取已求值支持及受检合成父值。

use cosmos_index::u64_source_preflight_control_cost;

struct Marker;

const SUPPORT: Option<u64> = u64_source_preflight_control_cost::<Marker>();

/// 测试消费者完整保留 Option 与匹配 u64；不是资源准入或业务父的声明。
const fn parent_size() -> u64 {
    let bytes = core::mem::size_of::<Option<u64>>() + core::mem::size_of::<u64>();
    assert!(usize::BITS <= 64 || bytes <= u64::MAX as usize);
    bytes as u64
}

const FINAL_TEST_QUOTE: Option<u64> = match SUPPORT {
    Some(value) => value.checked_add(parent_size()),
    None => None,
};

#[test]
fn public_support_is_const_consumed_and_checked_composed_outside_crate() {
    let support = SUPPORT.expect("本目标静态支持必须可形成");
    let final_quote = FINAL_TEST_QUOTE.expect("测试父的受检合成必须成功");
    assert_eq!(Some(final_quote),support.checked_add(parent_size()));
    std::println!("crate外const: SUPPORT={SUPPORT:?}; parent={}; FINAL_TEST_QUOTE={FINAL_TEST_QUOTE:?}",parent_size());
}
