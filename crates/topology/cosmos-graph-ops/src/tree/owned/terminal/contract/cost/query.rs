use cosmos_foundation::{Error,ErrorCode,Result};
use super::super::super::cost::test::test_creation_control_cost;
/// E_stage=E_test+A_stage+C_request；静态部分只const，实际报价失败原样返回。
pub(in crate::tree::owned::terminal::contract) fn stage_control_query<K>()->Result<u64>{
 let quoted=test_creation_control_cost::<K>();let base=match quoted{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let added:u64=const{match super::added::<K>(){Some(value)=>value,None=>panic!("SOURCE_TREE_STAGE_STATIC_UNSUPPORTED")}};
 let checked=base.checked_add(added);
 match checked{Some(total)=>Ok(total),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
