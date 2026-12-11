use cosmos_foundation::Result;
use cosmos_graph_schema::{VertexKind,VertexU64PropertyView,PartialVertexU64PropertyView};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use crate::checked::to_u64;

/// 单个新位置经真实to_old读取旧全量/部分，再顺序写full/marker/payload。
/// Some值完整u64，None实际初始化0；无缺省哨兵或未初始化读取。精确整数，
/// O(1)时间/空间，无申请/取消轮询/回调/共享写；全部错误原样传回。
/// 输入域/map/view及输出Loan由调用方保活并预检，半写不发布结果。
pub(super) fn emit(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,
    old_full:&VertexU64PropertyView<'_,'_,'_>,old_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,index:usize,
    full:&mut LoanBuffer<'_,u64>,present:&mut LoanBuffer<'_,u8>,partial:&mut LoanBuffer<'_,u64>)->Result<()> {
    let converted=to_u64(index); let index64=converted?;
    let positioned=domain.position(index64); let new_position=positioned?;
    let mapped=map.to_old(new_position); let old_position=mapped?;
    let fetched=old_full.read(old_position); let full_value=fetched?;
    let read_partial=old_partial.read(old_position); let old_value=read_partial?;
    let marker:u8; let payload:u64;
    match old_value {Some(value)=>{marker=1;payload=value;},None=>{marker=0;payload=0;}}
    let mut written=full.append(full_value); written?;
    written=present.append(marker); written?;
    written=partial.append(payload); written?; Ok(())
}