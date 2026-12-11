use core::ops::Range;
use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,LoanBuffer};
use crate::{Position,SortedIndices,U64KeySource};
use super::{Oracle,s};

pub(crate) fn populate(o: &mut Oracle) {
    o.frame("capacity_error",&[],&[],s::<Error>(),false,&["error"]);
    o.frame("ok_or_else",&[s::<Option<u64>>()],&[],s::<Result<u64>>(),true,&["capacity_error"]);
    o.frame("old_size",&[],&[s::<usize>(),s::<Option<u64>>()],s::<Result<u64>>(),true,&["size_or_align","base_to_u64","ok_or_else"]);
    o.frame("old_add",&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,&["base_add","ok_or_else"]);
    o.frame("old_times",&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,&["base_mul","ok_or_else"]);
    o.frame("allocation_control_size",&[],&[],s::<usize>(),false,&["size_or_align"]);
    o.frame("old_query",&[],&[17*s::<u64>(),4*s::<u64>(),s::<Result<u64>>()],s::<Result<u64>>(),true,&["old_size","old_add","old_times","allocation_control_size"]);
    o.frame("new_query",&[],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["error"]);
    // 规划和运行共享同一组保留值；测试诊断本身不充当库算法帧。
    let plan_values = [2*s::<&[u64]>(),s::<U64KeySource<'_,u8>>(),3*s::<BufferLayout<u64>>(),
        s::<CancellationToken<'_>>(),8*s::<u64>(),s::<Option<u64>>(),s::<Result<u64>>()];
    o.frame("plan",&[],&plan_values,s::<Result<()>>(),true,&["source_new","layout","old_query","new_query","base_add","base_mul","base_to_u64","base_to_usize","to_u64","to_usize","count"]);
    let mut run_values = plan_values.to_vec();
    run_values.extend([3*s::<LoanBuffer<'_,u64>>(),s::<SortedIndices<'_,'_,'_,u8>>(),s::<&[u64]>(),s::<Range<u64>>(),s::<Position<'_,u8>>()]);
    run_values.extend([s::<&U64KeySource<'_,u8>>(),s::<&[u64]>(),3*s::<BufferLayout<u64>>(),s::<CancellationToken<'_>>(),
        s::<Result<SortedIndices<'_,'_,'_,u8>>>(),s::<Result<&[u64]>>(),s::<Result<Range<u64>>>(),
        s::<Result<Position<'_,u8>>>(),s::<Result<u64>>(),s::<Result<()>>(),s::<Error>()]);
    o.frame("run",&[],&run_values,s::<Result<()>>(),true,&["sort","lower","upper","equal","group","prefix","source_position","source_resolve","source_read","view_source_at","view_len"]);
}
