use cosmos_foundation::{CancellationToken, Result};
use crate::{Domain, Position, RelationView};
use crate::u64_cost::contract::Oracle;
use super::s;

type V = RelationView<'static,'static,'static,'static,u8,u16>;

pub(super) fn populate(o: &mut Oracle) {
    o.frame("relation_slice_len",&[s::<&[u64]>()],&[],s::<usize>(),false,&[]);
    o.frame("relation_check_domains",&[s::<&V>(),s::<&Domain<u8>>(),s::<&Domain<u16>>()],
        &[s::<bool>()],s::<Result<()>>(),true,&["ptr_eq","error"]);
    o.frame("relation_total_target_count",&[s::<&V>()],&[s::<&[u64]>(),s::<usize>()],s::<Result<u64>>(),false,&["relation_slice_len","to_u64"]);
    o.frame("relation_offsets_step",&[s::<&[u64]>(),s::<u64>(),s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[5*s::<usize>(),2*s::<u64>(),s::<Result<()>>(),s::<Result<u64>>(),3*s::<bool>()],s::<Result<bool>>(),true,
        &["observe","relation_slice_len","read","error"]);
    o.frame("relation_targets_step",&[s::<&[u64]>(),s::<u64>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[5*s::<usize>(),s::<u64>(),s::<Result<()>>(),s::<Result<u64>>(),3*s::<bool>()],s::<Result<bool>>(),true,
        &["observe","relation_slice_len","read","error"]);
    o.frame("relation_check",&[s::<&Domain<u8>>(),s::<&Domain<u16>>(),2*s::<&[u64]>(),s::<CancellationToken<'_>>()],
        &[7*s::<u64>(),6*s::<usize>(),s::<Result<()>>(),3*s::<Result<u64>>(),s::<Result<usize>>(),s::<Result<bool>>(),3*s::<bool>(),s::<V>()],
        s::<Result<V>>(),true,&["observe","domain_len","count","to_usize","to_u64","relation_slice_len","read","relation_offsets_step","relation_targets_step","error"]);
    o.frame("relation_row_bounds",&[s::<&V>(),s::<Position<'_,u8>>()],
        &[3*s::<u64>(),2*s::<usize>(),2*s::<Result<u64>>(),s::<Result<usize>>(),s::<(u64,u64)>()],
        s::<Result<(u64,u64)>>(),true,&["domain_resolve","to_usize","read"]);
    o.frame("relation_len",&[s::<&V>()],&[],s::<u64>(),false,&["domain_len"]);
    o.frame("relation_target_count",&[s::<&V>(),s::<Position<'_,u8>>()],
        &[s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),3*s::<u64>()],s::<Result<u64>>(),true,&["relation_row_bounds"]);
    o.frame("relation_target_at",&[s::<&V>(),s::<Position<'_,u8>>(),s::<u64>()],
        &[s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),5*s::<u64>(),s::<usize>(),s::<Result<usize>>(),s::<Result<u64>>(),s::<bool>()],
        s::<Result<Position<'_,u16>>>(),true,&["relation_row_bounds","to_usize","read","domain_position","error"]);
}
