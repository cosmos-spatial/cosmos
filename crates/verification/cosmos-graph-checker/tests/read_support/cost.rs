use core::mem::size_of;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_checker::{CheckedSourceTree as C, SourceTreeNodePosition as P,
    SourceTreeNodeKind as J, source_tree_read_control_cost};
use cosmos_index::{Position as SP, U64KeySource as Src};
use super::ReadProbe;

const fn s<T>() -> Option<u64> {
    let bytes=size_of::<T>();
    if usize::BITS>64 && bytes>u64::MAX as usize {None} else {Some(bytes as u64)}
}
pub const fn sum(terms:&[(u64,Option<u64>)]) -> Option<u64> {
    let mut total=0u64;let mut index=0;
    while index<terms.len() {
        let value=match terms[index].1 {Some(value)=>value,None=>return None};
        let term=match value.checked_mul(terms[index].0){Some(value)=>value,None=>return None};
        total=match total.checked_add(term){Some(value)=>value,None=>return None};index+=1;
    }
    Some(total)
}
/// 完整参数、全部匹配槽、完整Result与一个传播Error；仅const消费。
pub const fn terms<K>() -> [(u64,Option<u64>);13] {
    [(1,s::<&C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(3,s::<usize>()),
     (1,s::<Result<P<'_,'_,'_,'_,K>>>()),(3,s::<P<'_,'_,'_,'_,K>>()),
     (1,s::<Result<J<'_,'_,'_,'_,K>>>()),(1,s::<J<'_,'_,'_,'_,K>>()),
     (1,s::<SP<'_,K>>()),(1,s::<Result<u64>>()),(1,s::<u64>()),
     (1,s::<ReadProbe>()),(1,s::<Result<ReadProbe>>()),(1,s::<Error>())]
}
pub const fn h_probe<K>() -> Option<u64> {sum(&terms::<K>())}
/// 读取段E=Hprobe+C07D；持有的已有树/Source/输入/容量不在此重复建立或seal。
pub fn control<K>() -> Result<u64> {
    let error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let parent=const {h_probe::<K>()}.ok_or(error)?;
    let child=source_tree_read_control_cost::<K>()?;
    parent.checked_add(child).ok_or(error)
}
