//! 十五真实父和总价的独立完整对象参考。
pub(crate) mod reference;
mod checked;
#[test]
fn fifteen_parents_and_total_match_independent_u128() {
    let expected=reference::model(); let actual=super::square_root_query::parents(&super::square_root_query::inputs());
    for (index,(a,e)) in actual.into_iter().zip(expected.parents).enumerate() {assert_eq!(a.map(u128::from),Some(e),"父={index}");}
    const TOTAL:Option<u64>=crate::natural_square_root_control_cost(); assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08I_COST bits_plan_words_check_threshold_shift2_advance_work_public_clearstep_clear_shift1_compare_sub_finish={:?} total={}",expected.parents,expected.all);
}
