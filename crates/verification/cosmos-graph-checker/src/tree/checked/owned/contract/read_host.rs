//! 发布后新调用的完整读取宿主；原创建账目与输入均不参与本次计量。
extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use super::super::OwnedSourceTreeResult;
use crate::common::observe;
#[path="read_cost.rs"] mod cost;
#[path="read_scan.rs"] mod scan;
#[path="read_cancel.rs"] mod cancel;
pub(super) type Counts=(u64,u64);
pub(super) type Outcome=(Result<Counts>,LedgerSnapshot);
type Plan=(u64,u64,u64,u64);

/// 独立读取调用：B含G句柄、真实payload/control、参考全切片与State。
/// 两Reader共用物理块只计一次，clone不申请；所有Reader/位置先结束再seal。
/// O(n)时间/O(1)控制；错误保留，只有成功读取在seal后最后观察本次取消。
fn read_host<K>(result:&OwnedSourceTreeResult<K>,reference:&[u64],state:&CancellationState,shortfall:u64)->Result<Outcome>{
    let token=state.token();
    let observed=observe(token);observed?;
    let planned=read_plan(result,reference,state,shortfall);
    let plans=planned?;
    let (borrowed,control,reserved,limit)=plans;
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=created?;
    let ledger_ref=&ledger;
    let read=read_worker(result,reference,token);
    let finished=finish_read(read,ledger_ref,token);
    finished
}

/// 规划只读新调用，不复用创建账目；所有字节和加减乘受检，O(1)，无申请。
fn read_plan<K>(result:&OwnedSourceTreeResult<K>,reference:&[u64],_state:&CancellationState,shortfall:u64)->Result<Plan>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let owner=&result.owner;
    let df=owner.payload_allocation_bytes();
    let dc=owner.control_allocation_bytes();
    let handle_size=core::mem::size_of::<OwnedSourceTreeResult<K>>();
    let state_size=core::mem::size_of::<CancellationState>();
    let element_size=core::mem::size_of::<u64>();
    let reference_len=reference.len();
    let mut converted=checked_usize_to_u64(handle_size);
    let mut numeric=converted.ok_or(size_error);let handle=numeric?;
    converted=checked_usize_to_u64(state_size);numeric=converted.ok_or(size_error);let state=numeric?;
    converted=checked_usize_to_u64(element_size);numeric=converted.ok_or(size_error);let element=numeric?;
    converted=checked_usize_to_u64(reference_len);numeric=converted.ok_or(size_error);let count=numeric?;
    let mut checked=checked_mul(element,count);numeric=checked.ok_or(size_error);let key_bytes=numeric?;
    checked=checked_add(handle,df);numeric=checked.ok_or(size_error);let with_payload=numeric?;
    checked=checked_add(with_payload,dc);numeric=checked.ok_or(size_error);let with_control=numeric?;
    checked=checked_add(with_control,key_bytes);numeric=checked.ok_or(size_error);let with_reference=numeric?;
    checked=checked_add(with_reference,state);numeric=checked.ok_or(size_error);let borrowed=numeric?;
    numeric=cost::read_cost::<K>();let control=numeric?;
    checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let limit=numeric?;
    checked=checked_sub(limit,shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
    let assembled=(borrowed,control,reserved,limit);Ok(assembled)
}

/// 显式共享成功后借两个Reader消费；helper返回后才drop本地clone，无申请。
fn read_worker<K>(result:&OwnedSourceTreeResult<K>,reference:&[u64],token:CancellationToken<'_>)->Result<Counts>{
    let cloned=result.try_clone();
    let shared=cloned?;
    let shared_ref=&shared;
    let read=scan::with_readers(result,shared_ref,reference,token);
    drop(shared);
    read
}

/// 先seal，已有错误保持；只有成功读取才最后观察取消，不撤销原发布结果。
fn finish_read(read:Result<Counts>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
    let sealed=ledger.seal();sealed?;
    let result;
    match read {
        Err(read_error)=>result=Err(read_error),
        Ok(counts)=>{
            let observed=observe(token);
            match observed{Ok(())=>result=Ok(counts),Err(cancel_error)=>result=Err(cancel_error)}
        }
    }
    let snapshot=ledger.snapshot();
    let assembled=(result,snapshot);Ok(assembled)
}

struct K;

// 本helper只准备读宿主的已发布输入，不作为另一份完整发布预算证明。
fn published_fixture(keys:&[u64])->OwnedSourceTreeResult<K>{
 use cosmos_index::U64KeySource;
 use cosmos_memory::{BufferLayout,Building};
 use cosmos_runtime::BudgetedBuffer;
 let n=keys.len();let nodes=if n==0{0}else{2*n-1};let mut words=std::vec![n as u64];words.extend_from_slice(keys);let start=words.len();words.resize(start+2*nodes,0);
 if n!=0{for i in 0..n-1{words[start+i]=(n-1+i)as u64;words[start+nodes+i]=if i==n-2{(nodes-1)as u64}else{(i+1)as u64};}for i in 0..n{words[start+n-1+i]=(n-1-i)as u64;}}
 let source=U64KeySource::<K>::new(keys).unwrap();let state=CancellationState::new();
 let scratch=if n==0{0}else{((nodes-1+n)+7)/8};let layout=BufferLayout::<u64>::for_capacity(words.len() as u64).unwrap();
 let dc=cosmos_memory::SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
 let b=(keys.len()+words.len())as u64*8+core::mem::size_of::<U64KeySource<'_,K>>()as u64+core::mem::size_of::<CancellationState>()as u64;
 let e=crate::owned_source_tree_checker_control_cost::<K>().unwrap()+crate::owned_source_tree_result_control_cost::<K>().unwrap()+cosmos_runtime::resource_entry_control_cost::<u64>().unwrap();let l=b+e+layout.allocation_bytes()+(scratch as u64).max(dc);
 let ledger=ResourceLedger::new(b,e,l,l).unwrap();let mut building=BudgetedBuffer::<u64,Building>::try_allocate(&ledger,layout).unwrap();{let mut loan=building.loan();for word in words{loan.append(word).unwrap();}}
 let owner=building.freeze(layout.capacity()).ok().unwrap();let scratch=BudgetedBuffer::<u8,Building>::try_allocate(&ledger,BufferLayout::for_capacity(scratch as u64).unwrap()).unwrap();
 let checked=match crate::check_owned_source_tree(&source,owner,scratch,state.token()){Ok(value)=>value,Err(_)=>panic!("独立合法输入")};
 let prepared=match checked.try_prepare_for(&source){Ok(value)=>value,Err(_)=>panic!("完整准备")};drop(source);
 match prepared.finish_for_return(state.token()){Ok(value)=>value,Err(_)=>panic!("唯一发布")}
}

#[test]
fn read_host_empty_small_257_sources_and_nodes_and_actual_complete_bde(){
 for keys in [std::vec![],std::vec![u64::MAX],std::vec![0,0],(0..257_u64).map(|i|i%11).collect()]{
  let result=published_fixture(&keys);let state=CancellationState::new();let(read,snapshot)=read_host(&result,&keys,&state,0).unwrap();
  assert_eq!(read,Ok((keys.len()as u64,keys.len().saturating_sub(1)as u64)));assert_eq!(snapshot.state,cosmos_runtime::LedgerState::Sealed);assert_eq!(snapshot.used,snapshot.exit);assert_eq!(snapshot.pending,0);assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit);
  let expected_b=core::mem::size_of::<OwnedSourceTreeResult<K>>()as u64+result.owner.payload_allocation_bytes()+result.owner.control_allocation_bytes()+keys.len()as u64*8+core::mem::size_of::<CancellationState>()as u64;
  assert_eq!(snapshot.borrowed,expected_b);std::println!("07F read_host n={} B={} E={} U={} H={}",keys.len(),snapshot.borrowed,snapshot.exit,snapshot.used,snapshot.high_water);
  assert_eq!(read_host(&result,&keys,&state,1).err(),Some(Error::new(ErrorCode::BudgetExceeded)));
 }
}

#[test]
fn read_failure_seals_and_original_result_remains_valid(){
 let keys=[11_u64,29,11];let result=published_fixture(&keys);let state=CancellationState::new();let(read,snapshot)=read_host(&result,&[11,99,11],&state,0).unwrap();
 assert_eq!(read,Err(Error::new(ErrorCode::CandidateRejected)));assert_eq!(snapshot.state,cosmos_runtime::LedgerState::Sealed);assert_eq!(snapshot.used,snapshot.exit);let reader=result.reader().unwrap();assert_eq!(reader.read_source(reader.source_position(1).unwrap()).unwrap(),29);
}

#[test]
fn reader_and_source_identity_are_real_and_prior_to_private_out_of_range(){
 use super::super::OwnedSourceTreeNodePosition;
 let keys=[11_u64,29,11];let original=cosmos_index::U64KeySource::<K>::new(&keys).unwrap();let result=published_fixture(&keys);let clone=result.try_clone().unwrap();
 let first=result.reader().unwrap();let second=clone.reader().unwrap();
 assert_eq!(second.read_node(first.node_position(0).unwrap()).err(),Some(Error::new(ErrorCode::ContractMismatch)));
 assert_eq!(second.read_source(first.source_position(1).unwrap()),Err(Error::new(ErrorCode::ContractMismatch)));
 assert_eq!(first.read_source(original.position(1).unwrap()),Err(Error::new(ErrorCode::ContractMismatch)));
 let forged=OwnedSourceTreeNodePosition{reader:&first,index:usize::MAX};assert_eq!(second.read_node(forged).err(),Some(Error::new(ErrorCode::ContractMismatch)));
 assert_eq!(first.node_position(usize::MAX).err(),Some(Error::new(ErrorCode::InternalInvariantViolation)));
}
