use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexU64PropertyView as F,PartialVertexU64PropertyView as P,EdgeU64PropertyView as EF,PartialEdgeU64PropertyView as EP};
use cosmos_memory::{OwnedBuffer,Building,BufferLayout,BufferElement};
use cosmos_index::check_permutation;
use super::build_directed_u64_columns as build;
pub(super) fn owner<T:BufferElement>(n:u64)->OwnedBuffer<T,Building>{OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap()}

fn exercise(case:usize){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(4,&[0,0,0,2],&[0,1,1,0],c).unwrap();let new=DirectedGraphSource::new(4,&[1,1,0,1],&[3,3,1,1],c).unwrap();let foreign=DirectedGraphSource::new(4,&[0,0,0,2],&[0,1,1,0],c).unwrap();
 let mut qv=owner::<u64>(4);let mut qe=owner::<u64>(4);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(if case==7{foreign.vertex_domain()}else{old.vertex_domain()},new.vertex_domain(),&[2,0,3,1],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),new.edge_domain(),&[1,2,3,0],&mut eq,bits.loan(),c).unwrap();
 let vf=F::from_source(if case==8{&foreign}else{&old},&[10,20,30,40],c).unwrap();let vp=P::from_source(if case==9{&foreign}else{&old},&[1,0,1,1],&[0,u64::MAX,u64::MAX,7],c).unwrap();
 let ef=EF::from_source(if case==10{&foreign}else{&old},&[100,200,300,400],c).unwrap();let ep=EP::from_source(if case==11{&foreign}else{&old},&[0,1,1,0],&[u64::MAX,0,u64::MAX,99],c).unwrap();
 let mut a=owner::<u64>(if case==0{3}else{4});let mut b=owner::<u8>(if case==1{3}else{4});let mut d=owner::<u64>(if case==2{3}else{4});let mut e=owner::<u64>(if case==3{3}else{4});let mut f=owner::<u8>(if case==4{3}else{4});let mut g=owner::<u64>(if case==5{3}else{4});
 let mut al=a.loan();let mut bl=b.loan();let mut dl=d.loan();let mut el=e.loan();let mut fl=f.loan();let mut gl=g.loan();
 al.append(77).unwrap();bl.append(77).unwrap();dl.append(77).unwrap();el.append(77).unwrap();fl.append(77).unwrap();gl.append(77).unwrap();
 let state=CancellationState::new();if case==12{state.request_cancel();}
 let result=build(&old,&new,&vm,&em,&vf,&vp,&ef,&ep,&mut al,&mut bl,&mut dl,&mut el,&mut fl,&mut gl,state.token());
 if case==6{
  assert_eq!(result,Ok(()));assert_eq!(al.as_slice(),[30,10,40,20]);assert_eq!(bl.as_slice(),[1,1,1,0]);assert_eq!(dl.as_slice(),[u64::MAX,0,7,0]);
  assert_eq!(el.as_slice(),[200,300,400,100]);assert_eq!(fl.as_slice(),[1,1,0,0]);assert_eq!(gl.as_slice(),[0,u64::MAX,0,0]);
 }else{
  assert_eq!(result.unwrap_err().code,if case<6{ErrorCode::RepresentationCapacityExceeded}else if case==12{ErrorCode::Cancelled}else{ErrorCode::ContractMismatch});
  assert_eq!(al.as_slice(),[77]);assert_eq!(bl.as_slice(),[77]);assert_eq!(dl.as_slice(),[77]);assert_eq!(el.as_slice(),[77]);assert_eq!(fl.as_slice(),[77]);assert_eq!(gl.as_slice(),[77]);
 }
}
#[test]fn hand_oracle_non_inverse_orders_and_rebuild_nonempty_prefix(){exercise(6);}
#[test]fn six_unique_short_capacities_preserve_every_prefix(){for case in 0..6{exercise(case);}}
#[test]fn foreign_map_four_old_properties_and_cancel_preserve_outputs(){for case in 7..13{exercise(case);}}
#[test]fn empty_input_clears_all_six_nonempty_prefixes(){
 let c=CancellationToken::empty();let s=DirectedGraphSource::new(0,&[],&[],c).unwrap();let mut qv=owner::<u64>(0);let mut qe=owner::<u64>(0);let mut bits=owner::<u8>(0);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&[],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[],&mut eq,bits.loan(),c).unwrap();
 let vf=F::from_source(&s,&[],c).unwrap();let vp=P::from_source(&s,&[],&[],c).unwrap();let ef=EF::from_source(&s,&[],c).unwrap();let ep=EP::from_source(&s,&[],&[],c).unwrap();
 let mut a=owner::<u64>(1);let mut b=owner::<u8>(1);let mut d=owner::<u64>(1);let mut e=owner::<u64>(1);let mut f=owner::<u8>(1);let mut g=owner::<u64>(1);
 let mut al=a.loan();let mut bl=b.loan();let mut dl=d.loan();let mut el=e.loan();let mut fl=f.loan();let mut gl=g.loan();al.append(7).unwrap();bl.append(7).unwrap();dl.append(7).unwrap();el.append(7).unwrap();fl.append(7).unwrap();gl.append(7).unwrap();
 build(&s,&s,&vm,&em,&vf,&vp,&ef,&ep,&mut al,&mut bl,&mut dl,&mut el,&mut fl,&mut gl,c).unwrap();
 assert_eq!([al.len(),bl.len(),dl.len(),el.len(),fl.len(),gl.len()],[0;6]);
}