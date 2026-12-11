use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView, Position, U64KeySource, U64PropertyView};
use crate::u64_cost::contract::Oracle;
use super::s;

pub(super) fn populate(o: &mut Oracle) {
    type P = U64PropertyView<'static,'static,u8>;
    type M = PermutationView<'static,'static,'static,'static,u8>;
    // 已批准旧完整值作为抽象子链上界；旧独立逐帧测试在本轮直接回归中另核。
    o.frame("approved_permutation_bound",&[],&[],2290,false,&[]);
    o.frame("property_source_domain",&[s::<&U64KeySource<'_,u8>>()],&[],s::<&Domain<u8>>(),false,&[]);
    o.frame("property_source_values",&[s::<&U64KeySource<'_,u8>>()],&[],s::<&[u64]>(),false,&[]);
    o.frame("property_scalar",&[s::<&U64KeySource<'_,u8>>()],&[s::<&Domain<u8>>(),s::<&[u64]>(),s::<P>()],s::<P>(),false,&["property_source_domain","property_source_values"]);
    o.frame("property_len",&[s::<&P>()],&[],s::<u64>(),false,&["domain_len"]);
    o.frame("property_position",&[s::<&P>(),s::<u64>()],&[],s::<Result<Position<'_,u8>>>(),true,&["domain_position"]);
    o.frame("property_read",&[s::<&P>(),s::<Position<'_,u8>>()],&[s::<Result<u64>>(),s::<u64>(),s::<Result<usize>>(),s::<usize>()],s::<Result<u64>>(),true,&["domain_resolve","to_usize","read"]);
    o.frame("property_permutation",&[s::<&P>(),s::<&Domain<u8>>(),s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<LoanBuffer<'_,u8>>(),s::<CancellationToken<'_>>()],&[],s::<Result<M>>(),true,&["approved_permutation_bound"]);
    o.frame("property_check_domains",&[s::<&M>(),s::<&Domain<u8>>(),s::<&Domain<u8>>()],&[s::<bool>()],s::<Result<()>>(),true,&["ptr_eq","error"]);
    o.frame("property_step",&[s::<&P>(),s::<&Domain<u8>>(),s::<&M>(),s::<usize>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<u64>(),s::<u64>(),s::<Result<()>>(),s::<Result<u64>>(),s::<Result<Position<'_,u8>>>(),s::<Result<Position<'_,u8>>>(),s::<Position<'_,u8>>(),s::<Position<'_,u8>>(),s::<Result<u64>>(),s::<bool>(),s::<bool>(),s::<bool>()],
        s::<Result<bool>>(),true,&["observe","loan_len","to_u64","domain_position","approved_permutation_bound","property_read","loan_append","error"]);
    o.frame("property_migrate",&[s::<&P>(),s::<&Domain<u8>>(),s::<&M>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],
        &[s::<&Domain<u8>>(),s::<u64>(),s::<usize>(),s::<usize>(),s::<Result<()>>(),s::<Result<usize>>(),s::<bool>(),s::<bool>(),s::<Result<bool>>(),s::<&[u64]>(),s::<P>()],
        s::<Result<P>>(),true,&["observe","property_check_domains","ptr_eq","property_len","to_usize","loan_capacity","loan_truncate","loan_slice","property_step","error"]);
}
