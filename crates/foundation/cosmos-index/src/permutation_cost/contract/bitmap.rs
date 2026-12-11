use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_memory::{Bitmap,Dirty,LoanBuffer,MarkOutcome,Ready};
use super::{Oracle,frame,s,loan::LoanReference};

pub(super) struct BitmapReference { pub bytes:u128,pub prepare:u128,pub reset_step:u128,pub reset:u128,pub mark:u128 }

pub(super) fn reference(o:&Oracle,l:&LoanReference) -> BitmapReference {
    let capacity_error = frame(&[],&[],s::<Error>(),false,&[o.get("error")]);
    let ok_or = frame(&[s::<Option<usize>>()],&[],s::<Result<usize>>(),true,&[capacity_error]);
    let bool_u64 = frame(&[s::<bool>()],&[],s::<u64>(),false,&[]);
    let bytes = frame(&[s::<u64>()],&[s::<u64>(),s::<u64>(),s::<u64>(),s::<u64>(),s::<bool>(),s::<Option<usize>>()],
        s::<Result<usize>>(),true,&[bool_u64,o.get("base_to_usize"),ok_or]);
    let prepare = frame(&[s::<LoanBuffer<'_,u8>>(),s::<u64>()],&[s::<Result<usize>>(),s::<usize>(),s::<usize>(),s::<bool>(),s::<Bitmap<'_,Dirty>>(),s::<Error>()],
        s::<core::result::Result<Bitmap<'_,Dirty>,(Error,LoanBuffer<'_,u8>)>>(),true,&[bytes,l.capacity,capacity_error]);
    let reset_step = frame(&[s::<&mut Bitmap<'_,Dirty>>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<bool>(),s::<bool>(),s::<bool>(),s::<Result<usize>>(),s::<&mut [u8]>(),s::<&mut u8>(),s::<Result<()>>()],
        s::<Result<()>>(),true,&[o.get("token"),bytes,l.len,l.mut_slice,l.append,o.get("error")]);
    let reset = frame(&[s::<Bitmap<'_,Dirty>>(),s::<CancellationToken<'_>>()],
        &[s::<Bitmap<'_,Dirty>>(),s::<usize>(),s::<usize>(),s::<Result<()>>(),s::<Result<()>>(),s::<Result<usize>>(),s::<bool>(),s::<Bitmap<'_,Ready>>(),s::<Error>(),s::<Bitmap<'_,Dirty>>()],
        s::<core::result::Result<Bitmap<'_,Ready>,(Error,Bitmap<'_,Dirty>)>>(),true,&[reset_step,bytes,l.truncate]);
    let mark = frame(&[s::<&mut Bitmap<'_,Ready>>(),s::<u64>()],
        &[s::<bool>(),s::<usize>(),s::<u64>(),s::<Option<usize>>(),s::<Result<usize>>(),s::<u8>(),s::<u8>(),s::<u8>(),s::<&[u8]>(),s::<&mut [u8]>(),s::<&u8>(),s::<&mut u8>(),s::<bool>(),s::<MarkOutcome>()],
        s::<Result<MarkOutcome>>(),true,&[o.get("base_to_usize"),ok_or,l.slice,l.mut_slice,capacity_error]);
    BitmapReference { bytes,prepare,reset_step,reset,mark }
}
