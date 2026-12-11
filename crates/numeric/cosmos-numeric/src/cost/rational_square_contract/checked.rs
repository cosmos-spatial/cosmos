//! 十一来源及每父非主导未知、尺寸和乘加溢出的严格传播。
use super::super::{rational_square as r,rational_square_query as q,arithmetic::frame};
#[test]
fn eleven_sources_each_child_and_checked_boundaries_are_strict() {
    for i in 0..11 {
        let mut l=q::inputs();match i {0=>l.numeric=None,1=>l.error=None,2=>l.capacity=None,3=>l.max=None,
            4=>l.limb=None,5=>l.len=None,6=>l.observe=None,7=>l.limbs=None,8=>l.integer=None,9=>l.rational=None,10=>l.sqrt=None,_=>unreachable!()}
        assert_eq!(q::compute(&l),None);
    }
    let e=super::reference::model();
    for (f,n,h) in [(r::bits as fn(&[Option<u64>])->Option<u64>,3,0),(r::plan,2,1),(r::check,5,2),(r::natural,3,3),(r::public,5,4)] {
        for i in 0..n {let mut c=std::vec![Some(100000);n];c[i]=None;assert_eq!(f(&c),None);}
        let held=u64::try_from(e.held[h]).unwrap();
        assert_eq!(f(&[Some(u64::MAX-held)]),Some(u64::MAX));
        assert_eq!(f(&[Some(u64::MAX-held+1)]),None);
    }
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
    assert_eq!(u64::try_from(u128::from(u64::MAX)+1).ok(),None);
}
