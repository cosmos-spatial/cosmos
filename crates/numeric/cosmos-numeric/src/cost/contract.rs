//! 新数值完整费用的独立参考及私有失败接缝验证。

pub(crate) mod reference;
mod checked;

use super::{standard, common, natural, compare, capacity, accessors, query};

#[test]
fn all_new_frames_match_independent_u128() {
    let expected = reference::model();
    let actual_standard = [standard::ptr_intrinsic(),standard::metadata(standard::ptr_intrinsic()),
        standard::len_cost(),standard::get_intrinsic(),
        standard::index(&[standard::len_cost(),standard::get_intrinsic()]),standard::get_cost(),
        standard::ctlz(),standard::leading_cost()];
    for (actual, expected) in actual_standard.into_iter().zip(expected.standard) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    let leaf = query::inputs();
    let observe = common::observe(leaf.token,leaf.error);
    let read = common::read(leaf.get,leaf.error);
    assert_eq!(observe.map(u128::from),Some(expected.observe));
    assert_eq!(read.map(u128::from),Some(expected.read));
    assert_eq!(natural::construct(&[observe,leaf.len,read,leaf.leading,leaf.to_u64,leaf.binary,leaf.error]).map(u128::from),Some(expected.construct));
    let step = compare::step(&[observe,leaf.len,read]);
    assert_eq!(step.map(u128::from),Some(expected.step));
    assert_eq!(compare::compare(&[accessors::limbs(),leaf.len,step]).map(u128::from),Some(expected.compare));
    assert_eq!(capacity::capacity(&[leaf.ceil,leaf.layout_factory,leaf.error]).map(u128::from),Some(expected.capacity));
    let actual_accessors = [accessors::limbs(),accessors::bit_len(),accessors::max_bits(),
        accessors::limb_capacity(leaf.layout_capacity),accessors::allocation_layout()];
    for (actual, expected) in actual_accessors.into_iter().zip(expected.accessors) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const TOTAL: Option<u64> = crate::natural_representation_control_cost();
    assert_eq!(TOTAL.map(u128::from),Some(expected.all));
    std::println!("RBF08B_COST standard={:?} observe={} read={} construct={} step={} compare={} capacity={} accessors={:?} total={} NaturalRef={} NaturalCapacity={} ResultNaturalRef={} ResultNaturalCapacity={}",
        expected.standard,expected.observe,expected.read,expected.construct,expected.step,expected.compare,
        expected.capacity,expected.accessors,expected.all,core::mem::size_of::<crate::NaturalRef<'_>>(),
        core::mem::size_of::<crate::NaturalCapacity>(),core::mem::size_of::<cosmos_foundation::Result<crate::NaturalRef<'_>>>(),
        core::mem::size_of::<cosmos_foundation::Result<crate::NaturalCapacity>>());
}
