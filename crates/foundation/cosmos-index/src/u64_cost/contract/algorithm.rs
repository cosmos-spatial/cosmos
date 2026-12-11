use core::ops::Range;
use cosmos_foundation::{CancellationToken,Result};
use cosmos_memory::LoanBuffer;
use crate::{SortedIndices,U64KeySource,merge_cursor::MergeCursor};
use super::{Oracle,s};

pub(crate) fn populate(o: &mut Oracle) {
    o.frame("identity",&[s::<&mut LoanBuffer<'_,u64>>(),s::<usize>(),s::<CancellationToken<'_>>()],&[3*s::<usize>(),s::<u64>(),s::<Result<u64>>(),s::<Result<()>>()],s::<Result<bool>>(),true,&["observe","loan_len","to_u64","loan_append"]);
    o.frame("chunk",&[s::<&U64KeySource<'_,u8>>(),s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<&mut MergeCursor>(),s::<CancellationToken<'_>>()],&[s::<usize>(),5*s::<u64>(),s::<bool>(),2*s::<Result<u64>>(),s::<Result<()>>()],s::<Result<bool>>(),true,&["observe","read","source_key","loan_append"]);
    o.frame("pass",&[s::<&U64KeySource<'_,u8>>(),s::<&LoanBuffer<'_,u64>>(),s::<&mut LoanBuffer<'_,u64>>(),s::<usize>(),s::<CancellationToken<'_>>()],&[s::<&[u64]>(),4*s::<usize>(),s::<MergeCursor>(),s::<bool>(),s::<Result<bool>>(),s::<Result<()>>()],s::<Result<()>>(),true,&["observe","loan_slice","loan_truncate","loan_len","chunk"]);
    o.frame("sort",&[s::<&U64KeySource<'_,u8>>(),2*s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],&[s::<u64>(),4*s::<usize>(),2*s::<bool>(),s::<&[u64]>(),s::<SortedIndices<'_,'_,'_,u8>>(),s::<Result<usize>>(),s::<Result<bool>>(),s::<Result<()>>()],s::<Result<SortedIndices<'_,'_,'_,u8>>>(),true,&["observe","source_len","to_usize","loan_capacity","loan_truncate","identity","pass","loan_slice"]);
    for name in ["lower","upper"] {
        o.frame(name,&[s::<&SortedIndices<'_,'_,'_,u8>>(),s::<u64>(),s::<CancellationToken<'_>>()],&[3*s::<usize>(),s::<u64>(),2*s::<Result<u64>>()],s::<Result<u64>>(),true,&["observe","view_key_at","to_u64"]);
    }
    o.frame("equal",&[s::<&SortedIndices<'_,'_,'_,u8>>(),s::<u64>(),s::<CancellationToken<'_>>()],&[2*s::<u64>(),2*s::<Result<u64>>(),s::<Range<u64>>()],s::<Result<Range<u64>>>(),true,&["observe","lower","upper"]);
    o.frame("group_step",&[s::<&SortedIndices<'_,'_,'_,u8>>(),s::<&mut LoanBuffer<'_,u64>>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],&[2*s::<usize>(),3*s::<u64>(),3*s::<Result<u64>>(),s::<Result<()>>()],s::<Result<bool>>(),true,&["observe","view_key_at","to_u64","loan_append"]);
    o.frame("group",&[s::<&SortedIndices<'_,'_,'_,u8>>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],&[3*s::<usize>(),2*s::<u64>(),s::<bool>(),s::<&[u64]>(),s::<Result<usize>>(),s::<Result<u64>>(),s::<Result<bool>>(),s::<Result<()>>()],s::<Result<&[u64]>>(),true,&["observe","to_u64","count","to_usize","loan_capacity","loan_truncate","loan_append","loan_slice","group_step"]);
    o.frame("prefix_step",&[s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],&[s::<&[u64]>(),2*s::<usize>(),4*s::<u64>(),2*s::<Result<u64>>(),s::<Option<u64>>(),s::<Result<()>>()],s::<Result<bool>>(),true,&["observe","loan_len","loan_slice","read","base_add","loan_append"]);
    o.frame("prefix",&[s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],&[2*s::<usize>(),2*s::<u64>(),s::<bool>(),s::<&[u64]>(),s::<Result<usize>>(),s::<Result<u64>>(),s::<Result<bool>>(),s::<Result<()>>()],s::<Result<&[u64]>>(),true,&["observe","to_u64","count","to_usize","loan_capacity","loan_truncate","loan_append","loan_slice","prefix_step"]);
}
