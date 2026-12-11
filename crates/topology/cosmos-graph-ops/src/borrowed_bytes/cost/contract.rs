//! 独立完整类型u128参考，不调用生产H/Q生成expected。
use super::{frames as h,leaves as l,query as q};
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State};
use super::super::BorrowedByteRange as Range;
type Slot=Option<Range>;
pub(super) fn z<T>()->u128{core::mem::size_of::<T>()as u128}
pub(super) fn add(v:&[u128])->u128{v.iter().try_fold(0_u128,|a,b|a.checked_add(*b)).unwrap()}
pub(super) fn n(k:u128,v:u128)->u128{k.checked_mul(v).unwrap()}
pub(super) fn known(v:Option<u64>)->u128{u128::from(v.unwrap())}
pub(super) fn len<T>()->u128{let intrinsic=add(&[z::<*const[T]>(),z::<usize>()]);let metadata=add(&[z::<*const[T]>(),z::<usize>(),intrinsic]);add(&[z::<&[T]>(),z::<*const[T]>(),z::<usize>(),metadata])}
pub(super) fn addr<T>()->u128{let cast=add(&[z::<*const T>(),z::<*const ()>()]);let transmute=add(&[z::<*const ()>(),z::<usize>()]);add(&[z::<*const T>(),z::<*const ()>(),z::<usize>(),cast.max(transmute)])}
pub(super) fn expected_values<const N:usize,T>()->[u128;17]{
 [
add(&[n(1,z::<usize>()),n(1,z::<Option<u64>>()),n(1,z::<u64>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<u64>>())]),
add(&[n(3,z::<u64>()),n(1,z::<Option<u64>>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<u64>>())]),
add(&[n(3,z::<u64>()),n(1,z::<Option<u64>>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<u64>>())]),
add(&[n(3,z::<u64>()),n(1,z::<Option<u64>>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<u64>>())]),
add(&[n(4,z::<u64>()),n(1,z::<bool>()),n(2,z::<R<u64>>()),n(2,z::<Error>()),n(1,z::<Range>()),n(2,z::<Slot>()),n(1,z::<R<Slot>>())]),
add(&[n(1,z::<&[T]>()),n(3,z::<usize>()),n(1,z::<bool>()),n(4,z::<R<u64>>()),n(4,z::<u64>()),n(1,z::<*const T>()),n(4,z::<Error>()),n(1,z::<Slot>()),n(1,z::<R<Slot>>())]),
add(&[n(1,z::<&[T]>()),n(1,z::<R<Slot>>())]),
add(&[n(1,z::<Option<&State>>()),n(1,z::<&State>()),n(2,z::<usize>()),n(2,z::<R<u64>>()),n(2,z::<u64>()),n(1,z::<*const State>()),n(2,z::<Error>()),n(1,z::<Slot>()),n(1,z::<R<Slot>>())]),
add(&[n(1,z::<&[Slot;N]>()),n(1,z::<usize>()),n(1,z::<&[Slot]>()),n(1,z::<Option<&Slot>>()),n(1,z::<&Slot>()),n(1,z::<Slot>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<Slot>>())]),
add(&[n(1,z::<&mut[Slot;N]>()),n(1,z::<usize>()),n(1,z::<Slot>()),n(1,z::<&mut[Slot]>()),n(1,z::<Option<&mut Slot>>()),n(1,z::<&mut Slot>()),n(1,z::<ErrorCode>()),n(1,z::<Error>()),n(1,z::<R<()>>()),n(1,z::<()>())]),
add(&[n(2,z::<Slot>()),n(2,z::<Range>()),n(2,z::<u64>()),n(1,z::<bool>())]),
add(&[n(1,z::<&[Slot;N]>()),n(1,z::<usize>()),n(1,z::<R<Slot>>()),n(1,z::<Slot>()),n(1,z::<Range>()),n(2,z::<u64>()),n(2,z::<bool>()),n(1,z::<ErrorCode>()),n(2,z::<Error>()),n(1,z::<R<()>>()),n(1,z::<()>())]),
add(&[n(3,z::<&mut[Slot;N]>()),n(2,z::<&[Slot;N]>()),n(3,z::<usize>()),n(2,z::<R<Slot>>()),n(2,z::<Slot>()),n(3,z::<bool>()),n(3,z::<R<()>>()),n(4,z::<Error>()),n(1,z::<()>())]),
add(&[n(1,z::<Range>()),n(3,z::<u64>()),n(2,z::<R<u64>>()),n(1,z::<Error>())]),
add(&[n(1,z::<&[Slot;N]>()),n(1,z::<usize>()),n(4,z::<u64>()),n(5,z::<Slot>()),n(1,z::<R<Slot>>()),n(3,z::<Range>()),n(3,z::<bool>()),n(4,z::<R<u64>>()),n(4,z::<Error>())]),
add(&[n(2,z::<&mut[Slot;N]>()),n(2,z::<&[Slot;N]>()),n(2,z::<R<()>>()),n(2,z::<Error>()),n(1,z::<R<u64>>())]),
add(&[n(1,z::<&mut[Slot;N]>()),n(1,z::<R<u64>>())]),
]
}
#[test]
fn complete_borrowed_costs_and_strict_sources(){
 let expected=expected_values::<2,u64>();
 let actual=[h::to_u64(),h::add64(),h::sub64(),h::mul64(),h::make_range(),h::slice_range::<u64>(),h::u64_slice_range(),h::cancellation_range(),h::read_slot::<2>(),h::write_slot::<2>(),h::precedes(),h::validate_ranges::<2>(),h::sort_ranges::<2>(),h::range_length(),h::measure_sorted::<2>(),h::union_fixed::<2>(),h::union_two()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.map(u128::from),Some(e),"完整借入父{i}");}
 let convert=known(cosmos_foundation::checked_usize_to_u64_control_cost());let binary=known(cosmos_foundation::checked_u64_binary_control_cost());let error=known(cosmos_foundation::error_new_control_cost());
 let conv=add(&[expected[0],convert.max(error)]);let a=add(&[expected[1],binary.max(error)]);let sub=add(&[expected[2],binary.max(error)]);let mul=add(&[expected[3],binary.max(error)]);
 let make=add(&[expected[4],sub.max(a)]);
 let as_ptr=add(&[z::<&[u64]>(),z::<*const[u64]>(),z::<*const u64>()]);
 let slice=add(&[expected[5],len::<u64>().max(conv).max(mul).max(as_ptr).max(addr::<u64>()).max(make)]);
 let state=add(&[expected[7],conv.max(add(&[z::<&State>(),z::<*const State>()])).max(addr::<State>()).max(make)]);
 let g=z::<&[Slot]>();let gm=z::<&mut[Slot]>();let j=z::<&Slot>();let jm=z::<&mut Slot>();let oj=z::<Option<&Slot>>();let ojm=z::<Option<&mut Slot>>();
 let get=add(&[g,z::<usize>(),oj,add(&[g,n(2,z::<usize>()),z::<bool>(),j,oj,len::<Slot>().max(add(&[g,z::<usize>(),j]))])]);
 let get_mut=add(&[gm,z::<usize>(),ojm,add(&[gm,g,n(2,z::<usize>()),z::<bool>(),jm,ojm,len::<Slot>().max(add(&[gm,z::<usize>(),jm]))])]);
 assert_eq!(l::get().map(u128::from),Some(get));assert_eq!(l::get_mut().map(u128::from),Some(get_mut));
 let read=add(&[expected[8],get.max(error)]);let write=add(&[expected[9],get_mut.max(error)]);
 let validate=add(&[expected[11],read.max(error)]);let sort=add(&[expected[12],read.max(write).max(expected[10])]);
 let length=add(&[expected[13],sub.max(a)]);let measure=add(&[expected[14],read.max(length).max(a)]);
 let fixed=add(&[expected[15],validate.max(sort).max(measure)]);
 assert_eq!(const{q::u64_slice_range_control_cost()}.map(u128::from),Some(add(&[expected[6],slice])));
 assert_eq!(const{q::cancellation_range_control_cost()}.map(u128::from),Some(state));
 assert_eq!(const{q::union_two_control_cost()}.map(u128::from),Some(add(&[expected[16],fixed])));
 assert_eq!(l::maximum(&[Some(u64::MAX),None]),None);assert_eq!(l::sum(&[(0,None)]),None);
 assert_eq!(l::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(l::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
