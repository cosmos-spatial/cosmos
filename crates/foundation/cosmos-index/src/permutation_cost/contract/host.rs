use cosmos_foundation::{CancellationToken,Result};
use cosmos_memory::{BufferLayout,LoanBuffer};
use core::alloc::Layout;
use crate::{Domain,PermutationView,Position,SortedIndices,U64KeySource};
use super::{Oracle,frame,s,bitmap::BitmapReference,permutation::PermutationReference};

pub(super) fn reference(o:&Oracle,b:&BitmapReference,a:&PermutationReference) -> (u128,u128) {
    let query = frame(&[],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&[o.get("error")]);
    let plan_values = [s::<&[u64]>(),s::<CancellationToken<'_>>(),s::<U64KeySource<'_,u8>>(),s::<Domain<u8>>(),
        s::<BufferLayout<u64>>(),s::<BufferLayout<u64>>(),s::<BufferLayout<u64>>(),s::<BufferLayout<u8>>(),
        12*s::<u64>(),s::<Option<u64>>(),s::<u64>(),s::<Result<u64>>()];
    let h_plan = frame(&[],&plan_values,s::<Result<()>>(),true,&[]);
    // u8/u64的Layout公式分别实例化；其完整Layout<T>返回用实际T替换。
    let layout8 = o.get("layout") - s::<Result<BufferLayout<u64>>>() + s::<Result<BufferLayout<u8>>>();
    let native_size = frame(&[s::<&Layout>()],&[],s::<usize>(),false,&[]);
    let layout_query64 = frame(&[s::<&BufferLayout<u64>>()],&[s::<usize>()],s::<u64>(),false,&[native_size]);
    let layout_query8 = frame(&[s::<&BufferLayout<u8>>()],&[s::<usize>()],s::<u64>(),false,&[native_size]);
    assert_eq!(u128::from(crate::u64_cost::layout::allocation_query::<u64>().unwrap()),layout_query64);
    assert_eq!(u128::from(crate::u64_cost::layout::allocation_query::<u8>().unwrap()),layout_query8);
    let plan = h_plan + [o.get("source_new"),o.get("domain_new"),o.get("layout"),layout8,layout_query64,layout_query8,b.bytes,
        o.get("old_query"),query,o.get("source_len"),o.get("base_add"),o.get("base_mul"),o.get("base_to_u64"),o.get("base_to_usize"),o.get("to_u64"),o.get("to_usize")].into_iter().max().unwrap();
    let run_values = [h_plan,3*s::<LoanBuffer<'_,u64>>(),s::<LoanBuffer<'_,u8>>(),s::<SortedIndices<'_,'_,'_,u8>>(),s::<PermutationView<'_,'_,'_,'_,u8>>(),
        2*s::<Position<'_,u8>>(),s::<&U64KeySource<'_,u8>>(),s::<&Domain<u8>>(),3*s::<BufferLayout<u64>>(),s::<BufferLayout<u8>>(),
        s::<CancellationToken<'_>>(),s::<&[u64]>(),s::<Result<SortedIndices<'_,'_,'_,u8>>>(),s::<Result<PermutationView<'_,'_,'_,'_,u8>>>(),
        s::<Result<Position<'_,u8>>>(),s::<Result<u64>>(),s::<Result<()>>()];
    let run = frame(&[],&run_values,s::<Result<()>>(),true,&[a.adapt,a.check,a.to_old,a.to_new,a.len,o.get("domain_position"),o.get("source_read")]);
    (plan,run)
}
