//! 六父独立u128重建与未知传播接缝。

pub(crate) mod reference;
mod checked;

use super::{left_shift as shl, left_shift_query as q};

#[test]
fn six_parents_and_total_match_independent_u128() {
    let expected=reference::model();let leaf=q::inputs();
    let bits=shl::bits(&[leaf.limbs,leaf.len,leaf.bit,leaf.binary,leaf.error]);
    let plan=shl::plan(&[bits,leaf.capacity]);
    let preflight=shl::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let step=shl::step(&[leaf.observe,leaf.len,leaf.read,leaf.write,leaf.error]);
    let finish=shl::finish(&[leaf.write,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let shifted=shl::shl(&[leaf.observe,preflight,leaf.limbs,leaf.len,leaf.to_usize,step,finish,leaf.error]);
    for (actual,expected) in [bits,plan,preflight,step,finish,shifted].into_iter().zip(expected.parents) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const TOTAL:Option<u64>=crate::natural_left_shift_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08E_COST bits_plan_preflight_step_finish_shl={:?} total={} NaturalRef={} NaturalCapacity={} ResultNaturalRef={} ResultNaturalCapacity={}",
        expected.parents,expected.all,core::mem::size_of::<crate::NaturalRef<'_>>(),core::mem::size_of::<crate::NaturalCapacity>(),
        core::mem::size_of::<cosmos_foundation::Result<crate::NaturalRef<'_>>>(),core::mem::size_of::<cosmos_foundation::Result<crate::NaturalCapacity>>());
}
