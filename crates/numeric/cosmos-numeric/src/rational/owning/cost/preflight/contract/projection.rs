//! 真实三父/来源与新私有组合的有限独立验证；不重跑旧算术矩阵。

use cosmos_foundation::{Error, ErrorCode, checked_u64_binary_control_cost, error_new_control_cost};
use cosmos_memory::LoanBuffer;
use super::reference;
use super::super::project;
use super::super::super::{frames, query, rational_owning_creation_preflight_control_cost};

const STATIC_QUOTE: Option<u64> = rational_owning_creation_preflight_control_cost();

#[test]
fn real_parents_sources_and_const_quote_match_independent_u128() {
    let parents = reference::parents();
    let held = const { [frames::held()[0], frames::query(), frames::combine()] };
    for index in 0..parents.len() { assert_eq!(held[index].map(u128::from), Some(parents[index])); }
    let sources = const { query::source_terms() };
    let qm = const { cosmos_memory::two_buffer_query_control_cost() };
    let qr = const { cosmos_runtime::shared_result_query_planning_control_cost(cosmos_memory::two_buffer_query_control_cost()) };
    assert_eq!(sources[0], const { crate::natural_representation_control_cost() });
    assert_eq!(sources[5], qm);
    assert_eq!(sources[6], qr);
    assert_eq!(sources[7], const { cosmos_memory::shared_query_planning_control_cost() });
    let krt = const { cosmos_runtime::resource_entry_static_control_cost::<u32>() };
    assert_eq!(krt, Some(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap()));
    let called = [sources[0], qm, krt, qr, sources[7],
        const { checked_u64_binary_control_cost() }, const { error_new_control_cost() }];
    for value in called { assert!(value.is_some()); }
    let error_ref = core::mem::size_of::<ErrorCode>() as u128 + core::mem::size_of::<Error>() as u128;
    let add_ref = 2 * (2 * core::mem::size_of::<u64>() as u128 + core::mem::size_of::<Option<u64>>() as u128);
    assert_eq!(called[5].map(u128::from), Some(add_ref));
    assert_eq!(called[6].map(u128::from), Some(error_ref));
    let required = [const { query::all_held() }, const { query::static_support() },
        Some(u64::try_from(core::mem::size_of::<LoanBuffer<'static, u32>>()).unwrap())];
    for value in required { assert!(value.is_some()); }
    let independent_held = parents.map(|value| u64::try_from(value).ok());
    let expected = reference::project(required, independent_held, called);
    assert!(expected.is_some());
    assert_eq!(STATIC_QUOTE, expected);
    assert_eq!(const { rational_owning_creation_preflight_control_cost() }, expected);
    std::println!("NUMERIC_PREFLIGHT parents={parents:?}; called={called:?}; required={required:?}; quote={STATIC_QUOTE:?}");
}

#[test]
fn thirteen_required_positions_reject_unknown_and_gate_values_do_not_charge() {
    let required = [Some(11), Some(22), Some(33)];
    let held = [Some(10), Some(20), Some(30)];
    let called = [Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8)];
    assert_eq!(reference::project(required, held, called), Some(58));
    assert_eq!(project(required, held, called), Some(58));
    for index in 0..required.len() {
        let mut altered = required; altered[index] = None;
        assert_eq!(project(altered, held, called), None, "required[{index}]");
        assert_eq!(reference::project(altered, held, called), None);
    }
    for index in 0..held.len() {
        let mut altered = held; altered[index] = None;
        assert_eq!(project(required, altered, called), None, "held[{index}]");
        assert_eq!(reference::project(required, altered, called), None);
    }
    for index in 0..called.len() {
        let mut altered = called; altered[index] = None;
        assert_eq!(project(required, held, altered), None, "called[{index}]");
        assert_eq!(reference::project(required, held, altered), None);
    }
    let maximal_gates = [Some(u64::MAX); 3];
    assert_eq!(project(maximal_gates, held, called), Some(58));
    for index in 0..maximal_gates.len() {
        let mut altered = maximal_gates; altered[index] = None;
        assert_eq!(project(altered, held, called), None);
    }
}

#[test]
fn every_parent_child_sum_checks_max_and_non_dominant_overflow() {
    let required = [Some(0); 3];
    // 每次只有指定父子和触及 MAX；另一分支不让溢出被最终最大值掩盖。
    for node in 0..3 {
        let mut held = [Some(0); 3];
        let mut called = [Some(0); 7];
        match node {
            0 => { held[2] = Some(u64::MAX - 1); called[5] = Some(1); }
            1 => { held[0] = Some(u64::MAX - 1); called[0] = Some(1); }
            _ => { held[1] = Some(u64::MAX - 1); called[1] = Some(1); }
        }
        assert_eq!(reference::project(required, held, called), Some(u64::MAX));
        assert_eq!(project(required, held, called), Some(u64::MAX), "节点{node}最大合法和");
        match node {
            0 => { held[2] = Some(u64::MAX); held[0] = Some(u64::MAX); }
            1 => { held[0] = Some(u64::MAX); called[1] = Some(u64::MAX); }
            _ => { held[1] = Some(u64::MAX); }
        }
        assert_eq!(reference::project(required, held, called), None);
        assert_eq!(project(required, held, called), None, "节点{node}溢出不能被已知MAX分支隐藏");
    }
}
