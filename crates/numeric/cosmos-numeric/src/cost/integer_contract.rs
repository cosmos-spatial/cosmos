//! 四父、六真实来源及完整严格查询的有限独立费用验证。

mod reference;
mod checked;
mod i128_input;

#[test]
fn four_parents_and_complete_support_match_independent_u128() {
    let expected = reference::model();
    let input = super::integer_query::inputs();
    let sources = [input.numeric_complete,input.error,input.observe,input.limbs,input.len,input.natural_compare];
    for (actual,expected) in sources.into_iter().zip(expected.sources) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    let held = [super::integer::sign(),super::integer::magnitude(),
        super::integer::construct(&[Some(0);4]),super::integer::compare(&[Some(0);4])];
    for (actual,expected) in held.into_iter().zip(expected.held) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    for (actual,expected) in super::integer_query::parents(&input).into_iter().zip(expected.parents) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const TOTAL: Option<u64> = crate::integer_representation_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08J_COST held={:?} parents={:?} sources={:?} total={} IntegerSign={} IntegerRef={} SignTuple={} ResultIntegerRef={}",
        expected.held,expected.parents,expected.sources,expected.all,
        core::mem::size_of::<crate::IntegerSign>(),core::mem::size_of::<crate::IntegerRef<'_>>(),
        core::mem::size_of::<(crate::IntegerSign,crate::IntegerSign)>(),
        core::mem::size_of::<cosmos_foundation::Result<crate::IntegerRef<'_>>>());
}
