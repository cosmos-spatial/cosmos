//! u8/N18实例的独立宽参考；共用的手写期望节点保持测试子树可见。
use super::{frames as h,leaves as l,query as q};
use super::contract::{z,add,n,known,len,addr,expected_values};
use super::super::BorrowedByteRange as Range;
use cosmos_foundation::CancellationState as State;
type Slot=Option<Range>;
#[test]
fn graph_instances_independent_u128_and_const(){
 let expected=expected_values::<18,u8>(); let actual=[h::to_u64(),h::add64(),h::sub64(),h::mul64(),h::make_range(),h::slice_range::<u8>(),h::u8_slice_range(),h::cancellation_range(),h::read_slot::<18>(),h::write_slot::<18>(),h::precedes(),h::validate_ranges::<18>(),h::sort_ranges::<18>(),h::range_length(),h::measure_sorted::<18>(),h::union_fixed::<18>(),h::union_eighteen()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.map(u128::from),Some(e),"完整借入父{i}");}
 let convert=known(cosmos_foundation::checked_usize_to_u64_control_cost());let binary=known(cosmos_foundation::checked_u64_binary_control_cost());let error=known(cosmos_foundation::error_new_control_cost());
 let conv=add(&[expected[0],convert.max(error)]);let a=add(&[expected[1],binary.max(error)]);let sub=add(&[expected[2],binary.max(error)]);let mul=add(&[expected[3],binary.max(error)]);
 let make=add(&[expected[4],sub.max(a)]);
 let as_ptr=add(&[z::<&[u8]>(),z::<*const[u8]>(),z::<*const u8>()]);
 let slice=add(&[expected[5],len::<u8>().max(conv).max(mul).max(as_ptr).max(addr::<u8>()).max(make)]);
 let state=add(&[expected[7],conv.max(add(&[z::<&State>(),z::<*const State>()])).max(addr::<State>()).max(make)]);
 let g=z::<&[Slot]>();let gm=z::<&mut[Slot]>();let j=z::<&Slot>();let jm=z::<&mut Slot>();let oj=z::<Option<&Slot>>();let ojm=z::<Option<&mut Slot>>();
 let get=add(&[g,z::<usize>(),oj,add(&[g,n(2,z::<usize>()),z::<bool>(),j,oj,len::<Slot>().max(add(&[g,z::<usize>(),j]))])]);
 let get_mut=add(&[gm,z::<usize>(),ojm,add(&[gm,g,n(2,z::<usize>()),z::<bool>(),jm,ojm,len::<Slot>().max(add(&[gm,z::<usize>(),jm]))])]);
 assert_eq!(l::get().map(u128::from),Some(get));assert_eq!(l::get_mut().map(u128::from),Some(get_mut));
 let read=add(&[expected[8],get.max(error)]);let write=add(&[expected[9],get_mut.max(error)]);
 let validate=add(&[expected[11],read.max(error)]);let sort=add(&[expected[12],read.max(write).max(expected[10])]);
 let length=add(&[expected[13],sub.max(a)]);let measure=add(&[expected[14],read.max(length).max(a)]);
 let fixed=add(&[expected[15],validate.max(sort).max(measure)]);
 assert_eq!(const{q::u8_slice_range_control_cost()}.map(u128::from),Some(add(&[expected[6],slice])));
 assert_eq!(const{q::cancellation_range_control_cost()}.map(u128::from),Some(state));
 assert_eq!(const{q::union_eighteen_control_cost()}.map(u128::from),Some(add(&[expected[16],fixed])));
 assert_eq!(l::maximum(&[Some(u64::MAX),None]),None);assert_eq!(l::sum(&[(0,None)]),None);
 assert_eq!(l::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(l::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
