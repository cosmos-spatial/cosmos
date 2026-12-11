//! 十四生产父独立u128与strict合同验证。
pub(crate) mod reference;
mod checked;
#[test]
fn fourteen_parents_and_total_match_independent_u128() {
    let expected=reference::model(); let leaf=super::division_query::inputs(); let actual=super::division_query::parents(&leaf);
    for (actual,expected) in actual.into_iter().zip(expected.parents) {assert_eq!(actual.map(u128::from),Some(expected));}
    const TOTAL:Option<u64>=crate::natural_division_control_cost(); assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08G_COST bits_plan_preflight_words_clearstep_clear_shift_compare_sub_advance_qbit_work_finish_public={:?} total={}",expected.parents,expected.all);
}
