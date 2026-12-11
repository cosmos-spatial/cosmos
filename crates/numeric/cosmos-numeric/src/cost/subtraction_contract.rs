//! 五个减法生产父的独立位宽参考与严格未知传播接缝。

pub(crate) mod reference;
mod checked;

use super::{subtraction as sub, subtraction_query as q};

#[test]
fn five_parents_and_total_match_independent_u128() {
    let expected = reference::model();
    let leaf = q::inputs();
    let plan = sub::plan(&[leaf.bit,leaf.capacity]);
    let preflight = sub::preflight(&[leaf.bit,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let step = sub::step(&[leaf.observe,leaf.len,leaf.read,leaf.write,leaf.error]);
    let finish = sub::finish(&[leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let subtract = sub::sub(&[leaf.observe,preflight,leaf.compare,leaf.limbs,step,finish,leaf.error]);
    for (actual,expected) in [plan,preflight,step,finish,subtract].into_iter().zip(expected.parents) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const TOTAL: Option<u64> = crate::natural_subtraction_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08D_COST parents_plan_preflight_step_finish_sub={:?} total={}",expected.parents,expected.all);
}
