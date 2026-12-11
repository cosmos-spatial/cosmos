//! G09完整类型独参与真实业务报价外层合成。
mod reference;
mod checked;
use super::super::frames;
#[test]
fn complete_parent_types_and_static_runtime_costs_match_u128() {
    let expected=reference::held();
    let actual=[frames::plain_api(),frames::cancellable_api(),frames::run(),frames::token(),frames::inputs(),frames::input_facts(),frames::borrowed(),
        frames::dynamic_bound(),frames::domain_bound(),frames::layout_peak(),frames::control_query(),frames::budget(),frames::prepare(),frames::publish(),
        frames::terminate_before(),frames::terminate_after(),frames::number_fact(),frames::input_record(),frames::planning_record(),frames::observed_record(),frames::error_record(),frames::report()];
    for (index,(actual,expected)) in actual.into_iter().zip(expected).enumerate() {assert_eq!(actual,u64::try_from(expected).ok(),"完整父槽{index}");}
    let (h,k,e0)=reference::parts();assert_eq!(super::creation_static_parts(),Some((h,k,e0)));
    let owning=crate::rational_owning_control_cost().unwrap();
    let expected=u128::from(h).checked_add(u128::from(k.max(owning))).unwrap();
    let actual=match super::creation_control_cost(){Ok(value)=>value,Err(failure)=>panic!("真实报价失败：{:?}",failure.error)};
    assert_eq!(u128::from(actual),expected);
    std::println!("NUMERIC_CREATION_COST HΣ={h}; K={k}; E0={e0}; C_O={owning}; E={actual}; parents={:?}",actual_parents());
}
fn actual_parents()->[u64;22] {reference::held().map(|v|u64::try_from(v).unwrap())}
