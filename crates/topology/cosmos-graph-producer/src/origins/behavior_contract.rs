use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,OriginalSourceKind,VertexOriginsView as V,EdgeOriginsView as E};
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{OwnedBuffer,Building,BufferLayout,BufferElement};
use super::build_directed_origins as build;
pub(super) fn owner<T:BufferElement>(n:u64)->OwnedBuffer<T,Building>{OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap()}
fn exercise(case:usize){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(4,&[0,0,0,2],&[0,1,1,0],c).unwrap();let new=DirectedGraphSource::new(4,&[1,1,0,1],&[3,3,1,1],c).unwrap();let foreign=DirectedGraphSource::new(4,&[0,0,0,2],&[0,1,1,0],c).unwrap();
 let ra=Domain::<OriginalSourceKind>::new(5);let rb=Domain::<OriginalSourceKind>::new(5);
 let mut qv=owner::<u64>(4);let mut qe=owner::<u64>(4);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(if case==5{foreign.vertex_domain()}else{old.vertex_domain()},new.vertex_domain(),&[2,0,3,1],&mut vq,bits.loan(),c).unwrap();
 let em=check_permutation(if case==6{foreign.edge_domain()}else{old.edge_domain()},new.edge_domain(),&[1,2,3,0],&mut eq,bits.loan(),c).unwrap();
 let ov=V::from_source(if case==7{&foreign}else{&old},if case==10{&rb}else{&ra},&[0,3,3,4,6],&[2,0,2,1,3,1],c).unwrap();
 let oe=E::from_source(if case==8{&foreign}else{&old},if case==11{&rb}else{&ra},&[0,0,2,4,5],&[3,3,0,2,1],c).unwrap();
 let mut a=owner::<u64>(if case==0{4}else{5});let mut b=owner::<u64>(if case==1{5}else{6});let mut d=owner::<u64>(if case==2{4}else{5});let mut e=owner::<u64>(if case==3{4}else{5});
 let mut al=a.loan();let mut bl=b.loan();let mut dl=d.loan();let mut el=e.loan();for output in [&mut al,&mut bl,&mut dl,&mut el]{output.append(77).unwrap();}
 let state=CancellationState::new();if case==12{state.request_cancel();}
 let result=build(&old,&new,&vm,&em,if case==9{&rb}else{&ra},&ov,&oe,&mut al,&mut bl,&mut dl,&mut el,state.token());
 if case==4{assert_eq!(result,Ok(()));assert_eq!(al.as_slice(),[0,1,4,6,6]);assert_eq!(bl.as_slice(),[1,2,0,2,3,1]);assert_eq!(dl.as_slice(),[0,2,4,5,5]);assert_eq!(el.as_slice(),[3,3,0,2,1]);}
 else{assert_eq!(result.unwrap_err().code,if case<4{ErrorCode::RepresentationCapacityExceeded}else if case==12{ErrorCode::Cancelled}else{ErrorCode::ContractMismatch});for output in [&al,&bl,&dl,&el]{assert_eq!(output.as_slice(),[77]);}}
}
#[test]fn origins_handwritten_four_columns_and_nonempty_prefix_rebuild(){exercise(4);}
#[test]fn origins_four_short_capacities_keep_all_prefixes(){for case in 0..4{exercise(case);}}
#[test]fn origins_map_old_source_original_identity_and_pre_cancel_keep_prefixes(){for case in 5..13{exercise(case);}}
#[test]fn origins_empty_graph_keeps_offset_zero_and_nonempty_graph_empty_r_is_allowed(){
 for n in [0,1]{let c=CancellationToken::empty();let s=DirectedGraphSource::new(n,&[],&[],c).unwrap();let r=Domain::<OriginalSourceKind>::new(0);let off=[0,0];
 let ov=V::from_source(&s,&r,&off[..n as usize+1],&[],c).unwrap();let oe=E::from_source(&s,&r,&[0],&[],c).unwrap();
 let mut qv=owner::<u64>(n);let mut qe=owner::<u64>(0);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();let p=[0];
 let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&p[..n as usize],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[],&mut eq,bits.loan(),c).unwrap();
 let mut a=owner::<u64>(2);let mut b=owner::<u64>(1);let mut d=owner::<u64>(1);let mut e=owner::<u64>(1);let mut al=a.loan();let mut bl=b.loan();let mut dl=d.loan();let mut el=e.loan();for output in [&mut al,&mut bl,&mut dl,&mut el]{output.append(7).unwrap();}
 build(&s,&s,&vm,&em,&r,&ov,&oe,&mut al,&mut bl,&mut dl,&mut el,c).unwrap();assert_eq!(al.as_slice(),&off[..n as usize+1]);assert_eq!(bl.as_slice(),[]);assert_eq!(dl.as_slice(),[0]);assert_eq!(el.as_slice(),[]);
 }
}
