use cosmos_foundation::Result;
use cosmos_graph_checker::OwnedSourceTreeResult;
use cosmos_runtime::ResourceLedger;
use super::{types::{LifetimeKind,ReadPlan,ReadOutcome,Words},cost::require_lifetime_static,read::read_three};
/// 固定真实G和已取得计划；ledger失败也先drop G，读取错误无条件进入seal。
/// O(1)，新D=0；无输入/State借用、无report或共享非原子写。
pub(in crate::tree::owned::terminal::contract) fn run(result:OwnedSourceTreeResult<LifetimeKind>,plan:ReadPlan)->Result<ReadOutcome>{
 let _cover:u64=const{require_lifetime_static()};let ReadPlan{borrowed,control,limit}=plan;
 let requested=ResourceLedger::new(borrowed,control,limit,limit);let ledger=match requested{Ok(matched)=>matched,Err(error)=>{let _dropped:()=drop(result);return Err(error);}};
 let ledger_ref=&ledger;let read=consume_original(result);let finished=finish_read(read,ledger_ref);finished
}
/// clone后先结束原G，三个读取仅借clone；错误和成功均在返回前drop所有G。
/// 固定三次读O(1)，无申请/回调；共享原子句柄操作沿真实Result合同。
fn consume_original(original:OwnedSourceTreeResult<LifetimeKind>)->Result<Words>{
 let original_ref=&original;let cloned=original_ref.try_clone();
 match cloned{Err(error)=>{let _dropped:()=drop(original);Err(error)},Ok(clone)=>{
  let _original_dropped:()=drop(original);let clone_ref=&clone;let read=read_three(clone_ref);let _clone_dropped:()=drop(clone);read
 }}
}
/// 全部G/Reader/Position已结束，真实seal再快照；读取错误仍保存在成功收口观察内。
/// O(1)，无申请/新取消或报告。
fn finish_read(read:Result<Words>,ledger:&ResourceLedger)->Result<ReadOutcome>{
 let sealed=ledger.seal();match sealed{Err(error)=>return Err(error),Ok(())=>{}}
 let snapshot=ledger.snapshot();let outcome=ReadOutcome{read,snapshot};Ok(outcome)
}
