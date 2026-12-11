//! 独立 u128 按参数、局部和完整返回重建；下层完整能力只作叶来源。
use super::super::contract::reference::{model as old_model, s};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef};
use cosmos_foundation::{
    CancellationToken, Error, Result, checked_u64_binary_control_cost, error_new_control_cost,
};
pub(crate) struct Reference {
    pub(crate) held: [u128; 8],
    pub(crate) parents: [u128; 8],
    pub(crate) sources: [u128; 15],
    pub(crate) all: u128,
}
pub(crate) fn model() -> Reference {
    let old = old_model();
    let gcd = super::super::gcd_contract::reference::model();
    let sources = [
        old.all,
        error_new_control_cost().unwrap() as u128,
        old.accessors[1],
        checked_u64_binary_control_cost().unwrap() as u128,
        old.capacity,
        old.accessors[2],
        old.accessors[3],
        old.standard[2],
        old.observe,
        old.accessors[0],
        crate::integer_representation_control_cost().unwrap() as u128,
        crate::natural_division_control_cost().unwrap() as u128,
        crate::natural_gcd_control_cost().unwrap() as u128,
        gcd.parents[4],
        gcd.parents[5],
    ];
    let num = s::<&RationalRef<'_, '_>>() + s::<&IntegerRef<'_>>();
    let den = s::<&RationalRef<'_, '_>>() + s::<&NaturalRef<'_>>();
    let bits = 2 * s::<&IntegerRef<'_>>()
        + s::<IntegerSign>()
        + 2 * s::<&NaturalRef<'_>>()
        + 4 * s::<u64>()
        + 2 * s::<bool>()
        + s::<Option<u64>>()
        + s::<(u64, u64, u64, u64)>()
        + s::<Result<(u64, u64, u64, u64)>>()
        + s::<Error>();
    let plan = 2 * s::<&IntegerRef<'_>>()
        + s::<Result<(u64, u64, u64, u64)>>()
        + s::<(u64, u64, u64, u64)>()
        + 4 * s::<u64>()
        + 4 * s::<Result<NaturalCapacity>>()
        + 4 * s::<NaturalCapacity>()
        + s::<(
            NaturalCapacity,
            NaturalCapacity,
            NaturalCapacity,
            NaturalCapacity,
        )>()
        + s::<
            Result<(
                NaturalCapacity,
                NaturalCapacity,
                NaturalCapacity,
                NaturalCapacity,
            )>,
        >()
        + s::<Error>();
    let check = 2 * s::<&IntegerRef<'_>>()
        + 6 * s::<&[u32]>()
        + 4 * s::<&NaturalCapacity>()
        + s::<Result<(u64, u64, u64, u64)>>()
        + s::<(u64, u64, u64, u64)>()
        + 8 * s::<u64>()
        + 10 * s::<usize>()
        + 10 * s::<bool>()
        + s::<Result<()>>()
        + s::<Error>();
    let exact = 3 * s::<&NaturalRef<'_>>()
        + 4 * s::<&mut [u32]>()
        + 2 * s::<&NaturalCapacity>()
        + s::<CancellationToken<'_>>()
        + s::<Result<(NaturalRef<'_>, NaturalRef<'_>)>>()
        + s::<(NaturalRef<'_>, NaturalRef<'_>)>()
        + 2 * s::<NaturalRef<'_>>()
        + s::<&[u32]>()
        + s::<usize>()
        + s::<bool>()
        + s::<Result<NaturalRef<'_>>>()
        + s::<Error>();
    let normalize = 2 * s::<&IntegerRef<'_>>()
        + 14 * s::<&mut [u32]>()
        + 4 * s::<&NaturalCapacity>()
        + s::<CancellationToken<'_>>()
        + 2 * s::<Result<()>>()
        + 3 * s::<IntegerSign>()
        + s::<(IntegerSign, IntegerSign)>()
        + 4 * s::<&NaturalRef<'_>>()
        + 15 * s::<&[u32]>()
        + 4 * s::<[u32; 1]>()
        + 2 * s::<usize>()
        + 5 * s::<bool>()
        + 3 * s::<Result<NaturalRef<'_>>>()
        + 3 * s::<NaturalRef<'_>>()
        + s::<Result<IntegerRef<'_>>>()
        + s::<IntegerRef<'_>>()
        + s::<RationalRef<'_, '_>>()
        + s::<Result<RationalRef<'_, '_>>>()
        + s::<Error>();
    let copy = 4 * s::<&[u32]>()
        + 4 * s::<&mut [u32]>()
        + 2 * s::<&NaturalCapacity>()
        + 2 * s::<u64>()
        + s::<IntegerSign>()
        + s::<CancellationToken<'_>>()
        + 2 * s::<Result<usize>>()
        + 2 * s::<usize>()
        + 2 * s::<Result<NaturalRef<'_>>>()
        + 2 * s::<NaturalRef<'_>>()
        + s::<Result<IntegerRef<'_>>>()
        + s::<IntegerRef<'_>>()
        + s::<RationalRef<'_, '_>>()
        + s::<Result<RationalRef<'_, '_>>>()
        + s::<Error>();
    let qcopy = copy + [sources[13], sources[14], sources[5], sources[10]].into_iter().max().unwrap();
    let qb = bits
        + [sources[10], sources[2], sources[3], sources[1]]
            .into_iter()
            .max()
            .unwrap();
    let qp = plan + qb.max(sources[4]);
    let qc = check
        + [qb, sources[5], sources[6], sources[7], sources[1]]
            .into_iter()
            .max()
            .unwrap();
    let qe = exact
        + [sources[11], sources[9], sources[7], sources[1]]
            .into_iter()
            .max()
            .unwrap();
    let qn = normalize
        + [
            sources[8],
            qc,
            sources[10],
            sources[12],
            sources[9],
            sources[7],
            qe,
            sources[1],
            qcopy,
        ]
        .into_iter()
        .max()
        .unwrap();
    let all = [
        sources[0],
        sources[10],
        sources[11],
        sources[12],
        num,
        den,
        qp,
        qn,
    ]
    .into_iter()
    .max()
    .unwrap();
    Reference {
        held: [num, den, bits, plan, check, exact, normalize, copy],
        parents: [num, den, qb, qp, qc, qe, qn, qcopy],
        sources,
        all,
    }
}
