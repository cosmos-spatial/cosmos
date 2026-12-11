//! F14的真实十八输入接线；宽半开地址参考与生产闭区间算法分离。
extern crate std;
use cosmos_foundation::CancellationState;
use super::super::raw::RawGraphInputs;
use std::vec::Vec;

pub(super) fn reference(raw:&RawGraphInputs<'_>,state:Option<&CancellationState>)->u64{
 let mut intervals=Vec::<(u128,u128)>::new();
 for values in[raw.sources,raw.targets,raw.p_v,raw.p_e,raw.vertex_full,raw.vertex_partial,raw.edge_full,raw.edge_partial,raw.vertex_origin_offsets,raw.vertex_origin_targets,raw.edge_origin_offsets,raw.edge_origin_targets,raw.edge_vertex_targets,raw.vertex_edge_targets]{if !values.is_empty(){let start=values.as_ptr().addr()as u128;let bytes=(values.len()as u128).checked_mul(8).unwrap();intervals.push((start,start.checked_add(bytes).unwrap()));}}
 for values in[raw.vertex_present,raw.edge_present,raw.vertex_edge_present]{if !values.is_empty(){let start=values.as_ptr().addr()as u128;intervals.push((start,start.checked_add(values.len()as u128).unwrap()));}}
 if let Some(state)=state{let start=core::ptr::from_ref(state).addr()as u128;intervals.push((start,start.checked_add(core::mem::size_of::<CancellationState>()as u128).unwrap()));}
 intervals.sort_unstable();let mut last=0_u128;let mut total=0_u128;for(start,end)in intervals{let uncovered=start.max(last);if end>uncovered{total=total.checked_add(end-uncovered).unwrap();}last=last.max(end);}u64::try_from(total).unwrap()
}
fn fixture<'a>(words:&'a[u64],bytes:&'a[u8])->RawGraphInputs<'a>{RawGraphInputs{n:0,r:7,sources:&words[0..1],targets:&words[1..2],p_v:&words[2..3],p_e:&words[3..4],vertex_full:&words[4..5],vertex_present:&bytes[0..1],vertex_partial:&words[5..6],edge_full:&words[6..7],edge_present:&bytes[1..2],edge_partial:&words[7..8],vertex_origin_offsets:&words[8..9],vertex_origin_targets:&words[9..10],edge_origin_offsets:&words[10..11],edge_origin_targets:&words[11..12],edge_vertex_targets:&words[12..13],vertex_edge_present:&bytes[2..3],vertex_edge_targets:&words[13..14]}}
#[test]
fn all_eighteen_slots_and_full_tails_match_reference(){
 let words=[0_u64;32];let bytes=[0_u8;8];let state=CancellationState::new();
 for slot in 0..17{let mut raw=fixture(&words,&bytes);let extra64=&words[20..23];let extra8=&bytes[4..7];match slot{0=>raw.sources=extra64,1=>raw.targets=extra64,2=>raw.p_v=extra64,3=>raw.p_e=extra64,4=>raw.vertex_full=extra64,5=>raw.vertex_present=extra8,6=>raw.vertex_partial=extra64,7=>raw.edge_full=extra64,8=>raw.edge_present=extra8,9=>raw.edge_partial=extra64,10=>raw.vertex_origin_offsets=extra64,11=>raw.vertex_origin_targets=extra64,12=>raw.edge_origin_offsets=extra64,13=>raw.edge_origin_targets=extra64,14=>raw.edge_vertex_targets=extra64,15=>raw.vertex_edge_present=extra8,16=>raw.vertex_edge_targets=extra64,_=>unreachable!()};
  for cancellation in[None,Some(&state)]{let mut observed=None;assert_eq!(super::super::borrowed::borrowed_graph_bytes(&raw,cancellation,&mut observed).unwrap(),reference(&raw,cancellation));assert!(observed.is_none());}
 }
 let mut raw=fixture(&words,&bytes);raw.sources=&words[..4];raw.targets=&words[2..6];raw.vertex_present=&bytes[..4];raw.edge_present=&bytes[1..3];raw.vertex_origin_offsets=&words[8..9];raw.edge_origin_offsets=raw.vertex_origin_offsets;
 let mut observed=None;assert_eq!(super::super::borrowed::borrowed_graph_bytes(&raw,None,&mut observed).unwrap(),reference(&raw,None));
}
