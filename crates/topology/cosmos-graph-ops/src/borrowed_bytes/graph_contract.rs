//! 十八槽新增实例；独立小域逐字节计量，不复用排序/合并或制造非法引用。
use super::*;
fn range(first:u64,last:u64)->Slot{Some(Range{first,last})}
fn image(a:&[Slot;18])->[(u64,u64,bool);18]{a.map(|slot|match slot{Some(r)=>(r.first,r.last,true),None=>(0,0,false)})}
#[test]
fn eighteen_slots_union_and_invalid_last_slot(){
 let mut input=[None;18];for(i,slot)in input.iter_mut().enumerate(){let first=(17-i)%7;let last=(first+3).min(8);*slot=range(first as u64,last as u64);}
 let expected=(0..9).filter(|&x|input.iter().any(|slot|match slot{Some(r)=>r.first<=x&&x<=r.last,None=>false})).count()as u64;
 assert_eq!(union_eighteen(&mut input),Ok(expected));
 let mut nested=[None;18];nested[0]=range(0,8);nested[5]=range(3,4);nested[17]=range(0,8);assert_eq!(union_eighteen(&mut nested),Ok(9));
 let mut invalid=[None;18];invalid[0]=range(0,100);invalid[17]=range(50,40);let original=image(&invalid);assert_eq!(union_eighteen(&mut invalid),Err(Error::new(ErrorCode::InternalInvariantViolation)));assert_eq!(image(&invalid),original);
 let mut maximum=[None;18];maximum[17]=range(u64::MAX,u64::MAX);assert_eq!(union_eighteen(&mut maximum),Ok(1));
 let mut whole=[None;18];whole[17]=range(0,u64::MAX);assert_eq!(union_eighteen(&mut whole),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 let mut overflow=[None;18];overflow[0]=range(0,u64::MAX-1);overflow[17]=range(u64::MAX,u64::MAX);assert_eq!(union_eighteen(&mut overflow),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
#[test]
fn real_u8_aliases_and_full_slices(){
 let values=[0_u8,1,2,3,4,5,6,7,8];
 for(left,right,expected)in[(&values[..],&values[..],9),(&values[..5],&values[3..],9),(&values[..],&values[2..4],9),(&values[..0],&values[..],9),(&values[..0],&values[..0],0)]{
  let mut slots=[None;18];slots[0]=crate::borrowed_bytes::u8_slice_range(left).unwrap();slots[17]=crate::borrowed_bytes::u8_slice_range(right).unwrap();assert_eq!(union_eighteen(&mut slots),Ok(expected));
 }
}
