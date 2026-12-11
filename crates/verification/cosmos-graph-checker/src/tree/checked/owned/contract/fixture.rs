use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout,Building,Frozen,SharedControlLayout,bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use super::cost;

/// 手工完整块只经真实Layout/Loan/append/freeze；失败完整回收返回Building。
pub(super) fn load<'l>(ledger:&'l ResourceLedger,words:&[u64])->Result<BudgetedBuffer<'l,u64,Frozen>>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let length=words.len();let converted=checked_usize_to_u64(length);let capacity=converted.ok_or(size_error)?;
 let requested=BufferLayout::for_capacity(capacity);let layout=requested?;let allocated=BudgetedBuffer::<u64,Building>::try_allocate(ledger,layout);let mut owner=allocated?;
 let built={let mut loan=owner.loan();let mut at=0;while at<length{let found=words.get(at);let value=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};let appended=loan.append(value);appended?;at+=1;}Ok(())};let _:Result<()>=built;
 let frozen=owner.freeze(length);match frozen{Ok(value)=>Ok(value),Err(failure)=>{let(error,returned)=failure;drop(returned);Err(error)}}
}
/// n来自真实Source；完整父位和源位布局，所有换算受检，O(1)。
pub(super) fn marks_layout(n:u64)->Result<BufferLayout<u8>>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let requested=SourceTreeLayout::new(n);let tree=requested?;let count=tree.node_count();
 let converted=checked_usize_to_u64(count);let nodes=converted.ok_or(size_error)?;let parents=if nodes==0{0}else{nodes-1};
 let checked=checked_add(parents,n);let bits=checked.ok_or(size_error)?;let counted=bitmap_storage_bytes(bits);let bytes=counted?;
 let converted=checked_usize_to_u64(bytes);let capacity=converted.ok_or(size_error)?;BufferLayout::for_capacity(capacity)
}
pub(super) fn marks(ledger:&ResourceLedger,n:u64)->Result<BudgetedBuffer<'_,u8,Building>>{let requested=marks_layout(n);let layout=requested?;BudgetedBuffer::try_allocate(ledger,layout)}
/// 仅精确逐字检查初始化片，O(n)/O(1)，不调用格式化或切片整体比较。
pub(super) fn check_same(actual:&[u64],expected:&[u64])->Result<()>{
 let count=actual.len();let other=expected.len();if count!=other{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let mut at=0;while at<count{let found=actual.get(at);let value=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};let found=expected.get(at);let expected=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};if value!=expected{return Err(Error::new(ErrorCode::CandidateRejected));}at+=1;}Ok(())
}
/// 有限阶段账目：B含真实Source对象、其全键、整个fixture与State。
/// E包括完整阶段/fixture父与真实支持；D为final+max(marks,可选control)，
/// 单列Pending allowance，不把它冒称实际存储。所有算术受检，O(1)，无申请。
pub(super) fn ledger<K>(source:&U64KeySource<'_,K>,words:&[u64],_state:&CancellationState,with_control:bool,pending:u64,shortfall:u64)->Result<ResourceLedger>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let n=source.len();let length=words.len();let source_size=core::mem::size_of::<U64KeySource<'_,K>>();let state_size=core::mem::size_of::<CancellationState>();
 let mut converted=checked_usize_to_u64(length);let mut numeric=converted.ok_or(size_error);let count=numeric?;
 converted=checked_usize_to_u64(source_size);numeric=converted.ok_or(size_error);let source_bytes=numeric?;
 converted=checked_usize_to_u64(state_size);numeric=converted.ok_or(size_error);let state_bytes=numeric?;
 let mut checked=checked_add(n,count);numeric=checked.ok_or(size_error);let key_words=numeric?;
 checked=checked_mul(key_words,8);numeric=checked.ok_or(size_error);let key_bytes=numeric?;
 checked=checked_add(key_bytes,source_bytes);numeric=checked.ok_or(size_error);let subtotal=numeric?;
 checked=checked_add(subtotal,state_bytes);numeric=checked.ok_or(size_error);let borrowed=numeric?;
 let requested=BufferLayout::<u64>::for_capacity(count);let final_layout=requested?;let df=final_layout.allocation_bytes();
 let requested_marks=marks_layout(n);let marks_layout=requested_marks?;let dm=marks_layout.allocation_bytes();
 let requested_control=SharedControlLayout::<u64>::for_type();let control_layout=requested_control?;let dc=control_layout.allocation_bytes();
 let mut tail=dm;if with_control&&dc>tail{tail=dc;}
 checked=checked_add(df,tail);numeric=checked.ok_or(size_error);let dynamic=numeric?;
 numeric=cost::quote::<K>();let control=numeric?;
 checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let base=numeric?;
 checked=checked_add(base,dynamic);numeric=checked.ok_or(size_error);let limit0=numeric?;
 checked=checked_add(limit0,pending);numeric=checked.ok_or(size_error);let limit=numeric?;
 checked=checked_sub(limit,shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
 ResourceLedger::new(borrowed,control,reserved,limit)
}
