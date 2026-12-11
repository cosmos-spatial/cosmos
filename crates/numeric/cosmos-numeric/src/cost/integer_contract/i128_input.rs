//! 四个输入父、八来源和完整旧支持的独立有限费用合同。
mod reference;
mod checked;

#[test]
fn four_parents_eight_sources_and_const_total_match_independent_u128() {
    use crate::cost::{i128_input as p, i128_input_query as q};
    let expected = reference::model();
    let leaf = q::inputs();
    let actual_sources = [leaf.numeric_complete, leaf.integer_complete, leaf.error, leaf.observe,
        leaf.write, leaf.range_to, leaf.natural_factory, leaf.integer_factory];
    for (actual, expected) in actual_sources.into_iter().zip(expected.sources) {
        assert_eq!(actual.map(u128::from), Some(expected));
    }
    let held = [p::denominator(&[Some(0);2]), p::write(&[Some(0);1]),
        p::prefix(&[Some(0);2]), p::bind(&[Some(0);5])];
    for (actual, expected) in held.into_iter().zip(expected.held) {
        assert_eq!(actual.map(u128::from), Some(expected));
    }
    for (actual, expected) in q::parents(&leaf).into_iter().zip(expected.parents) {
        assert_eq!(actual.map(u128::from), Some(expected));
    }
    const TOTAL: Option<u64> = crate::cost::i128_input_control_cost();
    let inline_total = const { crate::cost::i128_input_control_cost() };
    assert_eq!(TOTAL.map(u128::from), Some(expected.all));
    assert_eq!(inline_total, TOTAL);
    std::println!("I128_INPUT_COST held={:?} parents={:?} sources={:?} total={}",
        expected.held, expected.parents, expected.sources, expected.all);
}
