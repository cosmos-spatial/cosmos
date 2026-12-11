//! crate 外真实 const 与泛型 inline const 消费；完整入口独参归原私有合同。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, cancellation_token_creation_control_cost};
use cosmos_memory::BufferElement;
use cosmos_runtime::{resource_entry_control_cost, resource_entry_static_control_cost};

const TOKEN_CREATION: Option<u64> = cancellation_token_creation_control_cost();
const ENTRY_U8: Option<u64> = resource_entry_static_control_cost::<u8>();
const ENTRY_U32: Option<u64> = resource_entry_static_control_cost::<u32>();
const ENTRY_U64: Option<u64> = resource_entry_static_control_cost::<u64>();

/// 同时核查导出常量和真实泛型 inline const，与原 Result 查询作兼容性对照。
/// 独立逐帧 expected 在 Runtime 原合同中形成，此处不复制私有 Book 或费用公式。
fn check_entry<T: BufferElement>(exported_const: Option<u64>) {
    let inline_value = const { resource_entry_static_control_cost::<T>() };
    assert!(exported_const.is_some(), "当前具名支持目标必须可表示完整入口费用");
    assert_eq!(inline_value, exported_const);
    assert_eq!(resource_entry_control_cost::<T>().ok(), exported_const);
    println!("external_const.{}={exported_const:?}", core::any::type_name::<T>());
}

#[test]
fn public_static_support_is_really_const_consumed_for_closed_element_domain() {
    let from_state = size_of::<&CancellationState>() as u128
        + size_of::<Option<&CancellationState>>() as u128
        + size_of::<CancellationToken<'static>>() as u128;
    let empty = size_of::<Option<&CancellationState>>() as u128
        + size_of::<CancellationToken<'static>>() as u128;
    assert_eq!(TOKEN_CREATION.map(u128::from), Some(from_state.max(empty)));
    let inline_token = const { cancellation_token_creation_control_cost() };
    assert_eq!(inline_token, TOKEN_CREATION);
    check_entry::<u8>(ENTRY_U8);
    check_entry::<u32>(ENTRY_U32);
    check_entry::<u64>(ENTRY_U64);
    println!("external_const.token_creation={TOKEN_CREATION:?} from_state={from_state} empty={empty}");
}
