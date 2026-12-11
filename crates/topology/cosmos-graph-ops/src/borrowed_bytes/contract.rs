//! 私有纯整数参考不复制排序合并；真实借用不制造非法引用。
use super::*;
fn range(first:u64,last:u64)->Slot{Some(Range{first,last})}
fn original(a:&[Slot;2])->[(u64,u64,bool);2]{a.map(|s|match s{Some(r)=>(r.first,r.last,true),None=>(0,0,false)})}
#[test]
fn integer_union_endpoint_oracle_and_atomic_rejection(){
 for a in 0..6{for b in a..6{for c in 0..6{for d in c..6{
  let expected=(0..6).filter(|&x|(a<=x&&x<=b)||(c<=x&&x<=d)).count()as u64;
  for mut input in [[range(a,b),range(c,d)],[range(c,d),range(a,b)]]{assert_eq!(union_two(&mut input),Ok(expected));}
 }}}}
 for mut input in [[range(0,100),range(50,40)],[None,range(50,40)],[range(50,40),range(0,100)]]{
  let saved=original(&input);assert_eq!(union_two(&mut input),Err(Error::new(ErrorCode::InternalInvariantViolation)));assert_eq!(original(&input),saved);
 }
 assert_eq!(union_two(&mut[None,None]),Ok(0));assert_eq!(union_two(&mut[None,range(5,5)]),Ok(1));
 assert_eq!(union_two(&mut[range(u64::MAX,u64::MAX),None]),Ok(1));
 assert_eq!(union_two(&mut[range(0,u64::MAX),None]),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 assert_eq!(union_two(&mut[range(0,u64::MAX-1),range(u64::MAX,u64::MAX)]),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 assert_eq!(read_slot(&[None,None],2).err(),Some(Error::new(ErrorCode::InternalInvariantViolation)));
 assert_eq!(write_slot(&mut[None,None],2,None),Err(Error::new(ErrorCode::InternalInvariantViolation)));
}
#[test]
fn real_valid_borrows_alias_empty_and_state(){
 let words=[11_u64,29,11,0];let state=cosmos_foundation::CancellationState::new();
 for (left,right,expected) in [(&words[..],&words[..],32),(&words[..3],&words[1..],32),(&words[..],&words[1..3],32),(&words[..2],&words[2..],32),(&words[..0],&words[..],32),(&words[..0],&words[..0],0)]{
  let mut slots=[crate::borrowed_bytes::u64_slice_range(left).unwrap(),crate::borrowed_bytes::u64_slice_range(right).unwrap()];assert_eq!(union_two(&mut slots),Ok(expected));
 }
 let mut slots=[crate::borrowed_bytes::u64_slice_range(&words).unwrap(),crate::borrowed_bytes::cancellation_range(Some(&state)).unwrap()];
 assert_eq!(union_two(&mut slots),Ok(32+core::mem::size_of::<cosmos_foundation::CancellationState>()as u64));
 assert!(crate::borrowed_bytes::cancellation_range(None).unwrap().is_none());assert!(!state.token().is_cancelled());
}
