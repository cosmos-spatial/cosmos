use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub};
use cosmos_graph_schema::{SourceTreeLayout,OwnedSourceTreeLayout,SourceTreeCandidateView};
use cosmos_index::U64KeySource;
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{std,cost};
use super::super::emit_step::emit_step;
struct K;
type Counts=(usize,usize);
type Outcome=(Result<Counts>,LedgerSnapshot,LedgerSnapshot);

/// 真实temp经旧Producer构造并freeze；完整匹配错误owner，借用返回前结束。
fn temporary<'l>(source:&U64KeySource<'_,K>,layout:SourceTreeLayout,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->Result<BudgetedBuffer<'l,u64,Frozen>>{
 let allocation=layout.allocation_layout();let allocated=BudgetedBuffer::<u64,Building>::try_allocate(ledger,allocation);let mut owner=allocated?;
 let built={let mut loan=owner.loan();crate::build_source_tree(source,&mut loan,token)};built?;
 let expected=layout.element_count();let frozen=owner.freeze(expected);
 match frozen{Ok(value)=>Ok(value),Err(failure)=>{let(error,returned)=failure;drop(returned);Err(error)}}
}
/// 比较全部初始化前缀，仅安全get，不用Loan.read或无报价的切片整体相等。
fn compare_prefix(actual:&[u64],expected:&[u64])->Result<()>{
 let count=actual.len();let other=expected.len();if count!=other{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let mut at=0;while at<count{
  let found=actual.get(at);let value=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
  let found=expected.get(at);let reference=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
  if value!=reference{return Err(Error::new(ErrorCode::CandidateRejected));}at+=1;
 }Ok(())
}
/// 同一Loan第一步完成256字，第二步取消保持；成功返回的是取消证据计数。
fn work(source:&U64KeySource<'_,K>,temp:&BudgetedBuffer<'_,u64,Frozen>,output:&mut BudgetedBuffer<'_,u64,Building>,
 expected:&[u64],state:&CancellationState)->Result<Counts>{
 let token=state.token();let requested=OwnedSourceTreeLayout::new(source.len());let layout=requested?;
 let start=layout.tree_start();let needed=layout.element_count();
 let packed=temp.as_slice();let decoded=SourceTreeCandidateView::from_packed(source,packed,token);let view=decoded?;
 let mut loan=output.loan();let first=emit_step(source,&view,start,needed,&mut loan,token);let complete=first?;
 let before=loan.len();if complete||before!=256{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let compared=compare_prefix(loan.as_slice(),expected);compared?;
 state.request_cancel();let second=emit_step(source,&view,start,needed,&mut loan,token);
 match second{Err(error) if error.code==ErrorCode::Cancelled=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
 let after=loan.len();if before!=after{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let compared=compare_prefix(loan.as_slice(),expected);compared?;
 let counts=(before,after);Ok(counts)
}
/// 建账后所有可失败工作留在拥有式worker；任何早退均先归还temp/final。
fn copy_worker(source:&U64KeySource<'_,K>,old:SourceTreeLayout,allocation:cosmos_memory::BufferLayout<u64>,
 ledger:&ResourceLedger,expected:&[u64],state:&CancellationState)->Result<Counts>{
 let token=state.token();let produced=temporary(source,old,ledger,token);let temp=produced?;
 let allocated=BudgetedBuffer::<u64,Building>::try_allocate(ledger,allocation);let mut output=allocated?;
 let result=work(source,&temp,&mut output,expected,state);drop(output);drop(temp);result
}
/// B覆盖keys/参考前缀/State；真实完整temp+final预留。worker返回后统一seal，
/// 包括临时构建取消和第二次申请预算不足；before已无失败owner，H保留真实峰值。
fn copy_cancel_host(keys:&[u64],expected:&[u64],state:&CancellationState,shortfall:u64,cancel_before:bool)->Result<Outcome>{
 let token=state.token();let observed=crate::checked::observe(token);observed?;
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let source_result=U64KeySource::<K>::new(keys);let source=source_result?;let n=source.len();
 let requested=SourceTreeLayout::new(n);let old=requested?;let requested=OwnedSourceTreeLayout::new(n);let final_layout=requested?;
 let old_allocation=old.allocation_layout();let final_allocation=final_layout.allocation_layout();
 let dt=old_allocation.allocation_bytes();let df=final_allocation.allocation_bytes();
 let key_len=keys.len();let expected_len=expected.len();let state_size=core::mem::size_of::<CancellationState>();
 let mut converted=checked_usize_to_u64(key_len);let mut numeric=converted.ok_or(size_error);let key_count=numeric?;
 converted=checked_usize_to_u64(expected_len);numeric=converted.ok_or(size_error);let reference_count=numeric?;
 converted=checked_usize_to_u64(state_size);numeric=converted.ok_or(size_error);let state_bytes=numeric?;
 let mut checked=checked_add(key_count,reference_count);numeric=checked.ok_or(size_error);let words=numeric?;
 checked=checked_mul(words,8);numeric=checked.ok_or(size_error);let key_bytes=numeric?;
 checked=checked_add(key_bytes,state_bytes);numeric=checked.ok_or(size_error);let borrowed=numeric?;
 numeric=cost::quote::<K>();let control=numeric?;
 checked=checked_add(dt,df);numeric=checked.ok_or(size_error);let dynamic=numeric?;
 checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let subtotal=numeric?;
 checked=checked_add(subtotal,dynamic);numeric=checked.ok_or(size_error);let limit=numeric?;
 checked=checked_sub(limit,shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
 let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=created?;
 let source_ref=&source;let ledger_ref=&ledger;if cancel_before{state.request_cancel();}
 let result=copy_worker(source_ref,old,final_allocation,ledger_ref,expected,state);let before=ledger.snapshot();
 let sealed=ledger.seal();sealed?;let after=ledger.snapshot();let assembled=(result,before,after);Ok(assembled)
}
#[test]
fn real_copy_256_step_same_state_cancel_preserves_entire_prefix_and_releases_both(){
 let keys:std::vec::Vec<u64>=(0..52).map(|i|i%7).collect();
 // 驱动独立按层序边构造参考列，不调用生产word/emit路径。
 let nodes=103;let mut expected=std::vec![52];expected.extend_from_slice(&keys);
 for at in 0..nodes{expected.push(if at<51{(2*at+1)as u64}else{(at-51)as u64});}
 for at in 0..nodes{expected.push(if at<51{(2*at+2)as u64}else{0});}
 assert_eq!(expected.len(),259);expected.truncate(256);
 let state=CancellationState::new();let(result,before,after)=copy_cancel_host(&keys,&expected,&state,0,false).unwrap();
 assert_eq!(result,Ok((256,256)));assert_eq!(before.pending,0);assert_eq!(before.used,before.exit);assert_eq!(before.high_water-before.borrowed-before.exit,1648+2072);
 assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.high_water,before.high_water);assert_eq!(after.state,cosmos_runtime::LedgerState::Sealed);
 std::println!("07F copy_cancel B={} E={} peak_dynamic={} H={}",before.borrowed,before.exit,before.high_water-before.borrowed-before.exit,before.high_water);
}

#[test]
fn copy_setup_budget_and_cancel_return_original_error_after_uniform_seal(){
 let keys:std::vec::Vec<u64>=(0..52).collect();let expected=[0_u64;256];
 for cancel in [false,true]{let state=CancellationState::new();let(result,before,after)=copy_cancel_host(&keys,&expected,&state,if cancel{0}else{1},cancel).unwrap();
  assert_eq!(result,Err(Error::new(if cancel{ErrorCode::Cancelled}else{ErrorCode::BudgetExceeded})));
  assert_eq!(before.used,before.exit);assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,cosmos_runtime::LedgerState::Sealed);
  assert_eq!(after.high_water,before.high_water);assert_eq!(after.high_water,after.borrowed+after.exit+1648);
 }
}
