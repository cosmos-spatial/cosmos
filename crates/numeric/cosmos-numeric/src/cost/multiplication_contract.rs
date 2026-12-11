//! 生产七父独立u128与严格未知传播验证。
pub(crate) mod reference;
mod checked;
use super::{multiplication as mul,multiplication_query as q,addition_query as a,addition};

#[test]
fn seven_parents_and_total_match_independent_u128() {
    let expected=reference::model(); let leaf=a::inputs();
    let write=addition::write(&[leaf.get_mut,leaf.error]);
    let bits=mul::bits(&[leaf.limbs,leaf.len,leaf.bit,leaf.binary,leaf.error]);
    let plan=mul::plan(&[bits,leaf.capacity]);
    let preflight=mul::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.limbs,leaf.error]);
    let clear=mul::clear(&[leaf.observe,leaf.len,write,leaf.error]);
    let step=mul::step(&[leaf.observe,leaf.len,leaf.read,write,leaf.error]);
    let finish=mul::finish(&[leaf.len,leaf.read,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let product=mul::mul(&[leaf.observe,preflight,leaf.limbs,leaf.len,clear,step,finish,leaf.error]);
    for (actual,expected) in [bits,plan,preflight,clear,step,finish,product].into_iter().zip(expected.parents) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const TOTAL:Option<u64>=crate::natural_multiplication_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all)); assert_eq!(q::compute(&leaf),TOTAL);
    std::println!("RBF08F_COST bits_plan_preflight_clear_step_finish_mul={:?} total={}",expected.parents,expected.all);
}
