//! 十二生产父的独立 u128 参考及严格未知合同。
pub(crate) mod reference;
mod checked;
#[test]
fn twelve_parents_and_total_match_independent_u128() {
    let expected=reference::model(); let actual=super::gcd_query::parents(&super::gcd_query::inputs());
    for (a,e) in actual.into_iter().zip(expected.parents) {assert_eq!(a.map(u128::from),Some(e));}
    const TOTAL:Option<u64>=crate::natural_gcd_control_cost(); assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08H_COST bits_plan_check_copystep_copy_prefix_remainder_pack_finish_short_work_public={:?} total={}",expected.parents,expected.all);
}
