//! 五阶段完整H/Q；跨段对象和返回不抵扣。
use super::{
    cost::{self, Inputs},
    host::Out,
};
use crate::cost::arithmetic::{frame, size};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef};
use cosmos_foundation::{CancellationState, CancellationToken, Error, Result};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::cmp::Ordering;
type P2<'a> = (&'a mut [u32], &'a mut [u32]);
type P4<'a> = (&'a mut [u32], &'a mut [u32], &'a mut [u32], &'a mut [u32]);
type C4 = (
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
);
const fn parameters() -> Option<u64> {
    frame(
        &[
            (1, size::<&ResourceLedger>()),
            (2, size::<&IntegerRef<'_>>()),
            (4, size::<&NaturalCapacity>()),
            (2, size::<BufferLayout<u32>>()),
            (1, size::<&CancellationState>()),
            (1, size::<CancellationToken<'_>>()),
        ],
        &[],
    )
}
const fn partitions() -> Option<u64> {
    frame(
        &[
            (8, size::<&mut [u32]>()),
            (1, size::<Result<P2<'_>>>()),
            (1, size::<P2<'_>>()),
            (1, size::<Result<P4<'_>>>()),
            (1, size::<P4<'_>>()),
        ],
        &[],
    )
}
const fn prefix() -> Option<u64> {
    frame(
        &[
            (2, size::<Result<()>>()),
            (7, size::<&[u32]>()),
            (3, size::<IntegerSign>()),
            (1, size::<(IntegerSign, IntegerSign)>()),
            (3, size::<&NaturalRef<'_>>()),
            (4, size::<&mut [u32]>()),
            (1, size::<Result<NaturalRef<'_>>>()),
            (1, size::<NaturalRef<'_>>()),
            (1, size::<usize>()),
            (1, size::<bool>()),
        ],
        &[],
    )
}
pub(super) const fn after_gcd(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, parameters()),
            (2, cost::owner_objects(&[])),
            (1, partitions()),
            (1, prefix()),
            (2, size::<&mut [u32]>()),
            (1, size::<Result<NaturalRef<'_>>>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn after_numerator(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, parameters()),
            (2, cost::owner_objects(&[])),
            (1, partitions()),
            (1, prefix()),
            (4, size::<&mut [u32]>()),
            (2, size::<Result<NaturalRef<'_>>>()),
            (1, size::<NaturalRef<'_>>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn after_denominator(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, parameters()),
            (2, cost::owner_objects(&[])),
            (1, partitions()),
            (1, prefix()),
            (4, size::<&mut [u32]>()),
            (2, size::<Result<NaturalRef<'_>>>()),
            (2, size::<NaturalRef<'_>>()),
            (1, size::<&NaturalRef<'_>>()),
            (1, size::<&[u32]>()),
            (1, size::<usize>()),
            (1, size::<bool>()),
            (1, size::<Result<IntegerRef<'_>>>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn inexact(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&ResourceLedger>()),
            (2, size::<&IntegerRef<'_>>()),
            (4, size::<&NaturalCapacity>()),
            (2, size::<BufferLayout<u32>>()),
            (1, size::<CancellationToken<'_>>()),
            (2, cost::owner_objects(&[])),
            (1, partitions()),
            (2, size::<Result<()>>()),
            (6, size::<&[u32]>()),
            (2, size::<&NaturalRef<'_>>()),
            (2, size::<&mut [u32]>()),
            (1, size::<Result<NaturalRef<'_>>>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn fill(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&ResourceLedger>()),
            (2, size::<BufferLayout<u32>>()),
            (1, size::<&CancellationState>()),
            (1, size::<CancellationToken<'_>>()),
            (1, size::<Result<BudgetedBuffer<'_, u32, Building>>>()),
            (1, size::<BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<&mut BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<LoanBuffer<'_, u32>>()),
            (1, size::<&BufferLayout<u32>>()),
            (2, size::<usize>()),
            (1, size::<&mut LoanBuffer<'_, u32>>()),
            (1, size::<&LoanBuffer<'_, u32>>()),
            (1, size::<Result<()>>()),
            (1, size::<bool>()),
            (1, size::<Result<BudgetedBuffer<'_, u32, Building>>>()),
            (1, size::<BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<&mut BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<LoanBuffer<'_, u32>>()),
            (1, size::<&BufferLayout<u32>>()),
            (3, size::<usize>()),
            (1, size::<bool>()),
            (2, size::<&mut LoanBuffer<'_, u32>>()),
            (2, size::<&LoanBuffer<'_, u32>>()),
            (1, size::<Result<()>>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn round2(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (2, size::<&[u32]>()),
            (2, size::<IntegerSign>()),
            (1, size::<&CancellationState>()),
            (28, size::<u64>()),
            (1, size::<CancellationToken<'_>>()),
            (1, size::<Result<()>>()),
            (8, size::<usize>()),
            (1, size::<Option<u64>>()),
            (2, size::<Result<NaturalRef<'_>>>()),
            (2, size::<NaturalRef<'_>>()),
            (2, size::<Result<IntegerRef<'_>>>()),
            (2, size::<IntegerRef<'_>>()),
            (2, size::<&IntegerRef<'_>>()),
            (1, size::<Result<C4>>()),
            (1, size::<C4>()),
            (4, size::<NaturalCapacity>()),
            (4, size::<&NaturalCapacity>()),
            (2, size::<Result<BufferLayout<u32>>>()),
            (2, size::<BufferLayout<u32>>()),
            (2, size::<&BufferLayout<u32>>()),
            (1, size::<Result<u64>>()),
            (1, size::<bool>()),
            (1, size::<Result<ResourceLedger>>()),
            (1, size::<ResourceLedger>()),
            (1, size::<&ResourceLedger>()),
            (1, size::<Result<Ordering>>()),
            (1, size::<Out>()),
            (1, size::<Result<Out>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn parents(l: &Inputs) -> [Option<u64>; 5] {
    let loan = match &l.loan {
        Some(loan) => loan,
        None => return [None; 5],
    };
    let f = [Some(loan.fill), Some(loan.len), l.layout_capacity, l.error];
    let seam = [
        l.normalization,
        l.gcd,
        l.integer,
        l.numeric,
        l.observe,
        Some(loan.fill),
        Some(loan.len),
        Some(loan.mut_slice),
        l.layout_capacity,
        cost::split_out_cost(l),
        cost::split_workspace_cost(l),
        l.error,
    ];
    let i = [
        l.normalization,
        l.integer,
        l.numeric,
        l.observe,
        Some(loan.fill),
        Some(loan.len),
        Some(loan.mut_slice),
        l.layout_capacity,
        cost::split_out_cost(l),
        cost::split_workspace_cost(l),
        l.error,
    ];
    [
        fill(&f),
        after_gcd(&seam),
        after_numerator(&seam),
        after_denominator(&seam),
        inexact(&i),
    ]
}
pub(super) const fn compute(l: &Inputs) -> Option<u64> {
    round2(&cost::outer_children(l, frame(&[], &parents(l))))
}
/// 五阶段完整保守峰值，十四来源严格传播；只供const，不代机器栈或生产栈内注入证据。
pub(super) const fn static_control() -> Option<u64> {
    compute(&cost::inputs())
}
