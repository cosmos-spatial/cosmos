//! G09严格门槛；固定来源槽的未知和逐节点溢出，不扩数值算法矩阵。
use super::super::combine_creation_static;
use crate::cost::arithmetic::frame;
#[test]
fn strict_required_unknown_zero_and_overflow() {
    let held=[Some(1);22];let called=[Some(2);15];assert_eq!(combine_creation_static(&held,&called),Some((22,2,24)));
    for slot in 0..22 {let mut altered=held;altered[slot]=None;assert_eq!(combine_creation_static(&altered,&called),None);}
    for slot in 0..15 {let mut altered=called;altered[slot]=None;assert_eq!(combine_creation_static(&held,&altered),None);}
    let mut non_dominant=called;non_dominant[0]=Some(1000);non_dominant[14]=None;assert_eq!(combine_creation_static(&held,&non_dominant),None);
    let mut overflow=[Some(0);22];overflow[0]=Some(u64::MAX);overflow[1]=Some(1);assert_eq!(combine_creation_static(&overflow,&called),None);
    overflow[1]=Some(0);assert_eq!(combine_creation_static(&overflow,&called),None);
    assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
}
