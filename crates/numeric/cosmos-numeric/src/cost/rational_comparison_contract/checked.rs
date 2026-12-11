//! 五来源、各子链和完整类型乘加的严格未知/溢出边界。
use super::super::{arithmetic::frame,rational_comparison as r,rational_comparison_query as q};
#[test]
fn five_sources_and_each_parent_child_are_strict() {
    for i in 0..5 {
        let mut l=q::inputs();
        match i {0=>l.numeric=None,1=>l.integer=None,2=>l.rational=None,
            3=>l.multiplication=None,4=>l.observe=None,_=>unreachable!()}
        assert_eq!(q::compute(&l),None);
    }
    for (f,n,h) in [(r::plan as fn(&[Option<u64>])->Option<u64>,3,0),
        (r::check,3,1),(r::products,2,2),(r::compare,5,3)] {
        for i in 0..n {
            let mut children=std::vec![Some(100000);n]; children[i]=None;
            assert_eq!(f(&children),None);
        }
        let held=u64::try_from(super::reference::model().held[h]).unwrap();
        assert_eq!(f(&[Some(u64::MAX-held)]),Some(u64::MAX));
        assert_eq!(f(&[Some(u64::MAX-held+1)]),None);
    }
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
}
