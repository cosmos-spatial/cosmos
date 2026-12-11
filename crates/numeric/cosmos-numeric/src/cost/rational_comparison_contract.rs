//! 四生产父完整费用与五来源的有限独立验证。
mod checked;
pub(crate) mod reference;
#[test]
fn four_parents_and_five_sources_match_independent_u128() {
    let e=reference::model();
    let l=super::rational_comparison_query::inputs();
    let sources=[l.numeric,l.integer,l.rational,l.multiplication,l.observe];
    for (a,b) in sources.into_iter().zip(e.sources) {assert_eq!(a.map(u128::from),Some(b));}
    let held=[super::rational_comparison::plan(&[]),super::rational_comparison::check(&[]),
        super::rational_comparison::products(&[]),super::rational_comparison::compare(&[])];
    for (a,b) in held.into_iter().zip(e.held) {assert_eq!(a.map(u128::from),Some(b));}
    for (a,b) in super::rational_comparison_query::parents(&l).into_iter().zip(e.parents) {
        assert_eq!(a.map(u128::from),Some(b));
    }
    const C:Option<u64>=crate::rational_comparison_control_cost();
    assert_eq!(C.map(u128::from),Some(e.all));
    std::println!("RBF08L_COST held={:?} parents={:?} sources={:?} total={}",e.held,e.parents,e.sources,e.all);
}
