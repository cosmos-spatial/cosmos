//! 真实堆输入和创建上下文均结束后的结果生存；断言在受控宿主外。
use super::{std,plan::publish_plan};
use cosmos_foundation::CancellationState;
use cosmos_index::U64KeySource;
use cosmos_runtime::{ResourceLedger,LedgerState};
struct K;
#[test]
fn prepared_outlives_real_vec_source_then_result_outlives_ledger_and_state(){
 let result={
  let state=CancellationState::new();let ledger;
  let prepared={
   let keys=std::vec![0_u64,u64::MAX,11,29,11];let source=U64KeySource::<K>::new(&keys).unwrap();
   let (b,e,r,l)=publish_plan(&keys,&source,0).unwrap();ledger=ResourceLedger::new(b,e,r,l).unwrap();
   let prepared=crate::prepare_owned_source_tree_result(&source,&ledger,state.token()).unwrap();
   drop(source);drop(keys);prepared
  };
  let result=match prepared.finish_for_return(state.token()){Ok(value)=>value,Err((_error,returned))=>{drop(returned);panic!("真实独立准备应可发布")}};
  assert_eq!(ledger.snapshot().state,LedgerState::ClosedWithResult);result
 };
 let clone=result.try_clone().unwrap();
 {let reader=result.reader().unwrap();assert_eq!(reader.source_count(),5);assert_eq!(reader.node_count().unwrap(),9);}
 drop(result);
 {let reader=clone.reader().unwrap();for(i,expected)in [0,u64::MAX,11,29,11].into_iter().enumerate(){assert_eq!(reader.read_source(reader.source_position(i as u64).unwrap()).unwrap(),expected);}}
 drop(clone);
}
