//! 完整规范化费用及严格传播的独立有限验证。
mod checked;
pub(crate) mod reference;
#[test]
fn normalization_parents_and_sources_match_independent_u128() {
    let e = reference::model();
    let l = super::rational_normalization_query::inputs();
    let sources = [
        l.numeric, l.error, l.bit, l.binary, l.capacity, l.max, l.limb, l.len, l.observe, l.limbs,
        l.integer, l.division, l.gcd, l.copy, l.prefix,
    ];
    for (a, b) in sources.into_iter().zip(e.sources) {
        assert_eq!(a.map(u128::from), Some(b));
    }
    let h = [
        super::rational_normalization::numerator(&[]),
        super::rational_normalization::denominator(&[]),
        super::rational_normalization::bits(&[]),
        super::rational_normalization::plan(&[]),
        super::rational_normalization::check(&[]),
        super::rational_normalization::exact(&[]),
        super::rational_normalization::normalize(&[]),
        super::rational_normalization::copy_normalized(&[]),
    ];
    for (a, b) in h.into_iter().zip(e.held) {
        assert_eq!(a.map(u128::from), Some(b));
    }
    for (a, b) in super::rational_normalization_query::parents(&l)
        .into_iter()
        .zip(e.parents)
    {
        assert_eq!(a.map(u128::from), Some(b));
    }
    const C: Option<u64> = crate::rational_normalization_control_cost();
    assert_eq!(C.map(u128::from), Some(e.all));
    std::println!(
        "RBF08K_COST held={:?} parents={:?} sources={:?} total={}",
        e.held,
        e.parents,
        e.sources,
        e.all
    );
}
