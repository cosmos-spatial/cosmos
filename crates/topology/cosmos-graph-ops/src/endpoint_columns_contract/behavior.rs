use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,check_permutation};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState};
use super::{host,host_cost};

pub(super) fn sample(case:usize,shortfall:u64,state:&CancellationState)->cosmos_foundation::Result<host::Outcome>{
 let os=[0,1,0,2];let ot=[1,1,1,0];let pv=if case==2{[2,0,2,1]}else{[2,0,3,1]};let pe=if case==4{[1,3,0,4]}else{[1,3,0,2]};
 host::endpoints_round_trip(4,&os,if case==1{&ot[..3]}else{&ot},if case==3{&pv[..3]}else{&pv},&pe,shortfall,state)
}
#[test] fn behavior_full_sample_empty_and_isolated_resources(){
 let state=CancellationState::new();let(r,s)=sample(0,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.high_water,s.limit);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 let a=[];let b=[];let p=[];let q=[];let(r,s)=host::endpoints_round_trip(0,&a,&b,&p,&q,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.limit,s.borrowed+s.exit);assert_eq!(s.used,s.exit);
 let p=[2,0,3,1];let(r,s)=host::endpoints_round_trip(4,&a,&b,&p,&q,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.high_water,s.limit);assert_eq!(s.limit-s.borrowed-s.exit,33);
}
#[test] fn rebinding_real_generate_dirty_workspace_final_rebuild_and_independent_tampers(){
 for mode in 0..4{
 let os=[0,1,0,2];let ot=[1,1,1,0];let pv=[2,0,3,1];let pe=[1,3,0,2];let c=CancellationToken::empty();let old=DirectedGraphSource::new(4,&os,&ot,c).unwrap();
 let (v,e,b)=host::workspace_plan(4,4).unwrap();let control=host_cost::host_control_cost().unwrap();let borrowed=host::borrowed_bytes(&os,&ot,&pv,&pe).unwrap();let limit=borrowed+control+v.allocation_bytes()+3*e.allocation_bytes()+b.allocation_bytes();let ledger=ResourceLedger::new(borrowed,control,limit,limit).unwrap();
 let mut qv=BudgetedBuffer::try_allocate(&ledger,v).unwrap();let mut qe=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut marks=BudgetedBuffer::try_allocate(&ledger,b).unwrap();let mut so=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut to=BudgetedBuffer::try_allocate(&ledger,e).unwrap();
 {
 let mut s=so.loan();let mut t=to.loan();host::generate(&old,&pv,&pe,&mut qv,&mut qe,&mut marks,&mut s,&mut t,c).unwrap();assert_eq!(s.as_slice(),[3,0,1,1]);assert_eq!(t.as_slice(),[3,1,3,3]);
 // 仅驱动污染真实已初始化工作片，证明第二轮实际重建，未新增生产入口。
 qv.loan().as_mut_slice().fill(u64::MAX);qe.loan().as_mut_slice().fill(u64::MAX);marks.loan().as_mut_slice().fill(255);
 if mode==1{s.as_mut_slice()[0]=2;}if mode==2{t.as_mut_slice()[0]=2;}if mode==3{s.as_mut_slice().copy_from_slice(&[0,3,2,2]);t.as_mut_slice().copy_from_slice(&[0,2,0,0]);}
 let new=DirectedGraphSource::new(4,s.as_slice(),t.as_slice(),c).unwrap();let result=host::final_check(&old,&new,&pv,&pe,&mut qv,&mut qe,&mut marks,c);
 if mode==0{assert_eq!(result,Ok(()));}else{assert_eq!(result.unwrap_err().code,ErrorCode::CandidateRejected);}
 assert_eq!(qv.loan().as_slice(),[1,3,0,2]);assert_eq!(qe.loan().as_slice(),[2,0,3,1]);
 }
 drop(to);drop(so);drop(marks);drop(qe);drop(qv);assert_eq!(ledger.snapshot().used,control);ledger.seal().unwrap();
 }
}
#[test] fn rebinding_temporary_maps_never_bind_final_source_even_empty(){
 for n in [0,1]{let c=CancellationToken::empty();let os=[0];let ot=[0];let pv=[0];let pe=[0];let os=&os[..n];let ot=&ot[..n];let pv=&pv[..n];let pe=&pe[..n];let old=DirectedGraphSource::new(n as u64,os,ot,c).unwrap();
 let(v,e,b)=host::workspace_plan(n as u64,n as u64).unwrap();let control=host_cost::host_control_cost().unwrap();let borrowed=host::borrowed_bytes(os,ot,pv,pe).unwrap();let limit=borrowed+control+v.allocation_bytes()+3*e.allocation_bytes()+b.allocation_bytes();let ledger=ResourceLedger::new(borrowed,control,limit,limit).unwrap();
 let mut qv=BudgetedBuffer::try_allocate(&ledger,v).unwrap();let mut qe=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut marks=BudgetedBuffer::try_allocate(&ledger,b).unwrap();let mut so=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut to=BudgetedBuffer::try_allocate(&ledger,e).unwrap();
 {let mut s=so.loan();let mut t=to.loan();
 {let nv=Domain::<VertexKind>::new(n as u64);let ne=Domain::<EdgeKind>::new(n as u64);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),&nv,pv,&mut vq,marks.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),&ne,pe,&mut eq,marks.loan(),c).unwrap();
 cosmos_graph_producer::build_directed_renumbered_endpoints(&old,&nv,&ne,&vm,&em,&mut s,&mut t,c).unwrap();let new=DirectedGraphSource::new(n as u64,s.as_slice(),t.as_slice(),c).unwrap();
 assert_eq!(cosmos_graph_checker::check_directed_endpoint_renumbering(&old,&new,&vm,&em,c).unwrap_err().code,ErrorCode::ContractMismatch);}
 let new=DirectedGraphSource::new(n as u64,s.as_slice(),t.as_slice(),c).unwrap();host::final_check(&old,&new,pv,pe,&mut qv,&mut qe,&mut marks,c).unwrap();}
 drop(to);drop(so);drop(marks);drop(qe);drop(qv);ledger.seal().unwrap();
 }
}
#[test] fn behavior_end_to_end_257_has_complete_lengths_and_exact_last_edge(){
 extern crate std;
 let os=std::vec![0_u64;257];let mut ot=std::vec![0_u64;257];ot[256]=1;let pv=[1,0];let pe:std::vec::Vec<u64>=(0..257).collect();let state=CancellationState::new();
 let(r,s)=host::endpoints_round_trip(2,&os,&ot,&pv,&pe,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.high_water,s.limit);
 // 真 generate 的末边精确值另直接读取，端到端宿主不对外返回借用结果。
 let(v,e,b)=host::workspace_plan(2,257).unwrap();let control=host_cost::host_control_cost().unwrap();let borrowed=host::borrowed_bytes(&os,&ot,&pv,&pe).unwrap();let limit=borrowed+control+v.allocation_bytes()+3*e.allocation_bytes()+b.allocation_bytes();let ledger=ResourceLedger::new(borrowed,control,limit,limit).unwrap();
 let mut qv=BudgetedBuffer::try_allocate(&ledger,v).unwrap();let mut qe=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut marks=BudgetedBuffer::try_allocate(&ledger,b).unwrap();let mut so=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut to=BudgetedBuffer::try_allocate(&ledger,e).unwrap();
 {let old=DirectedGraphSource::new(2,&os,&ot,state.token()).unwrap();let mut sl=so.loan();let mut tl=to.loan();host::generate(&old,&pv,&pe,&mut qv,&mut qe,&mut marks,&mut sl,&mut tl,state.token()).unwrap();assert_eq!((sl.len(),tl.len()),(257,257));assert_eq!((sl.read(256).unwrap(),tl.read(256).unwrap()),(1,0));}
 drop(to);drop(so);drop(marks);drop(qe);drop(qv);ledger.seal().unwrap();
}
