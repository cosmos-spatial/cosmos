use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{OwnedBuffer,Building,BufferLayout,BufferElement,bitmap_storage_bytes};
use super::build_directed_renumbered_endpoints as build;
pub(super) fn owner<T:BufferElement>(n:u64)->OwnedBuffer<T,Building>{OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap()}

fn preflight(case:usize,empty:bool){
 let c=CancellationToken::empty();let n=if empty{0}else{4};let os=if empty{&[][..]}else{&[0,1,0,2][..]};let ot=if empty{&[][..]}else{&[1,1,1,0][..]};
 let old=DirectedGraphSource::new(n,os,ot,c).unwrap();let foreign=DirectedGraphSource::new(n,os,ot,c).unwrap();
 let nv=Domain::<VertexKind>::new(n);let ne=Domain::<EdgeKind>::new(n);let fv=Domain::<VertexKind>::new(n);let fe=Domain::<EdgeKind>::new(n);
 let pv=if empty{&[][..]}else{&[2,0,3,1][..]};let pe=if empty{&[][..]}else{&[1,3,0,2][..]};
 let mut qv=owner::<u64>(n);let mut qe=owner::<u64>(n);let mut marks=owner::<u8>(bitmap_storage_bytes(n).unwrap() as u64);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(if case==2||case==6{foreign.vertex_domain()}else{old.vertex_domain()},if case==3{&fv}else{&nv},pv,&mut vq,marks.loan(),c).unwrap();
 let em=check_permutation(if case==4{foreign.edge_domain()}else{old.edge_domain()},if case==5{&fe}else{&ne},pe,&mut eq,marks.loan(),c).unwrap();
 let mut so=owner::<u64>(if case==0||case==6{3}else{4});let mut to=owner::<u64>(if case==1{3}else{4});let mut s=so.loan();let mut t=to.loan();s.append(77).unwrap();t.append(88).unwrap();
 let state=CancellationState::new();if case==6{state.request_cancel();}
 let result=build(&old,&nv,&ne,&vm,&em,&mut s,&mut t,state.token());
 if case==7{assert_eq!(result,Ok(()));if empty{assert!(s.is_empty()&&t.is_empty());}else{assert_eq!(s.as_slice(),[3,0,1,1]);assert_eq!(t.as_slice(),[3,1,3,3]);}}
 else{assert_eq!(result.unwrap_err().code,if case==6{ErrorCode::Cancelled}else if case<2{ErrorCode::RepresentationCapacityExceeded}else{ErrorCode::ContractMismatch});assert_eq!(s.as_slice(),[77]);assert_eq!(t.as_slice(),[88]);}
}
#[test] fn hand_oracle_and_rebuild_nonempty_prefix(){preflight(7,false);}
#[test] fn each_short_capacity_preserves_both_prefixes(){preflight(0,false);preflight(1,false);}
#[test] fn all_four_map_ends_reject_same_length_foreign_domains_even_empty(){for case in 2..6{preflight(case,false);preflight(case,true);}}
#[test] fn cancellation_precedes_identity_and_capacity(){preflight(6,false);}
#[test] fn empty_build_clears_both_nonempty_prefixes(){preflight(7,true);}
#[test] fn zero_edges_retains_isolated_vertices_and_same_domain_automorphism(){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(4,&[],&[],c).unwrap();
 let mut qv=owner::<u64>(4);let mut qe=owner::<u64>(0);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),old.vertex_domain(),&[2,0,3,1],&mut vq,bits.loan(),c).unwrap();
 let em=check_permutation(old.edge_domain(),old.edge_domain(),&[],&mut eq,bits.loan(),c).unwrap();
 let mut so=owner::<u64>(1);let mut to=owner::<u64>(1);let mut s=so.loan();let mut t=to.loan();s.append(7).unwrap();t.append(8).unwrap();
 build(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,&mut s,&mut t,c).unwrap();assert!(s.is_empty()&&t.is_empty());
 assert_eq!(old.vertex_domain().resolve(vm.to_new(old.vertex_domain().position(3).unwrap()).unwrap()).unwrap(),2);
 // 非空同域自同构同样允许，不增加“必须不同对象”的条件。
 let old=DirectedGraphSource::new(1,&[0],&[0],c).unwrap();let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),old.vertex_domain(),&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),old.edge_domain(),&[0],&mut eq,bits.loan(),c).unwrap();
 build(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,&mut s,&mut t,c).unwrap();assert_eq!(s.as_slice(),[0]);assert_eq!(t.as_slice(),[0]);
}
