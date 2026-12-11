//! 加法七父及新标准链的独立参考验证，仅登记参考与失败接缝。

pub(crate) mod reference;
mod checked;

use super::{addition as a,addition_standard as s,addition_query as q};

#[test]
fn new_standard_and_seven_parents_match_independent_u128() {
    let expected = reference::model();
    let leaf = q::inputs();
    let actual_standard = [s::get_mut_intrinsic(),s::index_mut(&[leaf.len,s::get_mut_intrinsic()]),s::get_mut_cost(leaf.len),
        s::unchecked_sub_intrinsic(),s::checked_sub(s::unchecked_sub_intrinsic()),s::offset_intrinsic(),s::aggregate_intrinsic(),
        s::offset_len(&[s::offset_intrinsic(),s::aggregate_intrinsic()]),
        s::range_get(&[s::checked_sub(s::unchecked_sub_intrinsic()),leaf.len,s::offset_len(&[s::offset_intrinsic(),s::aggregate_intrinsic()])]),
        s::range_to(s::range_get(&[s::checked_sub(s::unchecked_sub_intrinsic()),leaf.len,s::offset_len(&[s::offset_intrinsic(),s::aggregate_intrinsic()])])),s::range_to_cost(leaf.len)];
    for (actual,expected) in actual_standard.into_iter().zip(expected.standard) { assert_eq!(actual.map(u128::from),Some(expected)); }
    let bits=a::bits(&[leaf.bit,leaf.binary,leaf.error]);
    let plan=a::plan(&[bits,leaf.capacity]);
    let preflight=a::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let write=a::write(&[leaf.get_mut,leaf.error]);
    let step=a::step(&[leaf.observe,leaf.len,leaf.read,write,leaf.error]);
    let finish=a::finish(&[write,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let add=a::add(&[leaf.observe,preflight,leaf.limbs,step,finish]);
    for (actual,expected) in [bits,plan,preflight,write,step,finish,add].into_iter().zip(expected.parents) { assert_eq!(actual.map(u128::from),Some(expected)); }
    const TOTAL: Option<u64> = crate::natural_addition_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08C_COST standard={:?} parents_bits_plan_preflight_write_step_finish_add={:?} total={}",expected.standard,expected.parents,expected.all);
}
