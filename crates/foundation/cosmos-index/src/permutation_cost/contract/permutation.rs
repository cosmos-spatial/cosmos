use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_memory::{Bitmap,Dirty,LoanBuffer,MarkOutcome,Ready};
use crate::{Domain,PermutationView,Position,SortedIndices,U64KeySource};
use super::{Oracle,frame,s,loan::LoanReference,bitmap::BitmapReference};

pub(super) struct PermutationReference { pub write:u128,pub step:u128,pub check:u128,pub adapt:u128,pub len:u128,pub to_old:u128,pub to_new:u128 }

pub(super) fn reference(o:&Oracle,l:&LoanReference,b:&BitmapReference) -> PermutationReference {
    let get_mut = frame(&[s::<&mut [u64]>(),s::<usize>()],&[],s::<Option<&mut u64>>(),false,&[]);
    let write = frame(&[s::<&mut [u64]>(),s::<usize>(),s::<u64>()],&[s::<Option<&mut u64>>(),s::<&mut u64>()],s::<Result<()>>(),true,&[get_mut,o.get("error")]);
    let step = frame(&[s::<&[u64]>(),s::<u64>(),s::<&mut LoanBuffer<'_,u64>>(),s::<&mut Bitmap<'_,Ready>>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<u64>(),s::<u64>(),s::<Result<u64>>(),s::<Result<usize>>(),s::<Result<u64>>(),s::<Result<MarkOutcome>>(),s::<MarkOutcome>(),s::<&mut [u64]>(),s::<Result<()>>()],
        s::<Result<bool>>(),true,&[o.get("observe"),o.get("read"),o.get("to_usize"),o.get("to_u64"),b.mark,l.mut_slice,write,o.get("error")]);
    let check = frame(&[s::<&Domain<u8>>(),s::<&Domain<u8>>(),s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<LoanBuffer<'_,u8>>(),s::<CancellationToken<'_>>()],
        &[s::<u64>(),s::<u64>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<Result<usize>>(),s::<Result<()>>(),
            s::<core::result::Result<Bitmap<'_,Dirty>,(Error,LoanBuffer<'_,u8>)>>(),s::<core::result::Result<Bitmap<'_,Ready>,(Error,Bitmap<'_,Dirty>)>>(),
            s::<Bitmap<'_,Dirty>>(),s::<Bitmap<'_,Ready>>(),s::<LoanBuffer<'_,u8>>(),s::<Bitmap<'_,Dirty>>(),s::<Error>(),s::<Result<bool>>(),s::<bool>(),s::<&[u64]>(),s::<PermutationView<'_,'_,'_,'_,u8>>()],
        s::<Result<PermutationView<'_,'_,'_,'_,u8>>>(),true,&[o.get("observe"),o.get("domain_len"),o.get("to_usize"),l.capacity,b.prepare,b.reset,l.truncate,l.fill,l.slice,step,o.get("error")]);
    let source_domain = frame(&[s::<&U64KeySource<'_,u8>>()],&[],s::<&Domain<u8>>(),false,&[]);
    let adapt = frame(&[s::<&SortedIndices<'_,'_,'_,u8>>(),s::<&Domain<u8>>(),s::<&mut LoanBuffer<'_,u64>>(),s::<LoanBuffer<'_,u8>>(),s::<CancellationToken<'_>>()],
        &[s::<&Domain<u8>>(),s::<&U64KeySource<'_,u8>>(),s::<&[u64]>()],s::<Result<PermutationView<'_,'_,'_,'_,u8>>>(),true,&[source_domain,check]);
    let len = frame(&[s::<&PermutationView<'_,'_,'_,'_,u8>>()],&[],s::<u64>(),false,&[o.get("domain_len")]);
    let query = || frame(&[s::<&PermutationView<'_,'_,'_,'_,u8>>(),s::<Position<'_,u8>>()],
        &[s::<u64>(),s::<u64>(),s::<usize>(),s::<Result<u64>>(),s::<Result<u64>>(),s::<Result<usize>>()],
        s::<Result<Position<'_,u8>>>(),true,&[o.get("domain_resolve"),o.get("to_usize"),o.get("read"),o.get("domain_position")]);
    PermutationReference { write,step,check,adapt,len,to_old:query(),to_new:query() }
}
