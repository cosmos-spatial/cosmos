//! 五父十一来源与受检费用的独立有限核验。
mod checked;
pub(crate) mod reference;
#[test]
fn five_parents_and_eleven_sources_match_independent_u128() {
    let e=reference::model();let l=super::rational_square_query::inputs();
    let sources=[l.numeric,l.error,l.capacity,l.max,l.limb,l.len,l.observe,l.limbs,l.integer,l.rational,l.sqrt];
    for (a,b) in sources.into_iter().zip(e.sources) {assert_eq!(a.map(u128::from),Some(b));}
    let held=[super::rational_square::bits(&[]),super::rational_square::plan(&[]),super::rational_square::check(&[]),
        super::rational_square::natural(&[]),super::rational_square::public(&[])];
    for (a,b) in held.into_iter().zip(e.held) {assert_eq!(a.map(u128::from),Some(b));}
    for (a,b) in super::rational_square_query::parents(&l).into_iter().zip(e.parents) {assert_eq!(a.map(u128::from),Some(b));}
    const C:Option<u64>=crate::rational_square_control_cost();
    assert_eq!(C.map(u128::from),Some(e.all));
    std::println!("RBF08M_COST held={:?} parents={:?} sources={:?} total={}",e.held,e.parents,e.sources,e.all);
}
