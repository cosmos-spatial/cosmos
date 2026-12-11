//! 十四真实来源及普通双owner完整H/Q；仅const，不代机器栈。
use super::host::Out;
use crate::contract::resource::cost as completion;
use crate::cost::{
    arithmetic::{frame, size},
    common, standard,
};
use crate::{
    IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef,
    integer_representation_control_cost, natural_gcd_control_cost,
    natural_representation_control_cost, rational_normalization_control_cost,
};
use cosmos_foundation::{
    CancellationState, CancellationToken, Error, Result, cancellation_token_control_cost,
    checked_u64_binary_control_cost, checked_usize_to_u64_control_cost, error_new_control_cost,
};
use cosmos_memory::{
    BufferLayout, Building, LoanBuffer, LoanControlCosts,
    buffer_layout_allocation_bytes_control_cost, buffer_layout_capacity_control_cost,
    buffer_layout_for_capacity_control_cost, loan_control_costs, two_buffer_query_control_cost,
};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};
use core::cmp::Ordering;
type P2<'a> = (&'a mut [u32], &'a mut [u32]);
type P4<'a> = (&'a mut [u32], &'a mut [u32], &'a mut [u32], &'a mut [u32]);
type C4 = (
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
);
pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) numeric: Option<u64>,
    pub(super) integer: Option<u64>,
    pub(super) normalization: Option<u64>,
    pub(super) gcd: Option<u64>,
    pub(super) loan: Option<LoanControlCosts>,
    pub(super) to_u64: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) layout_new: Option<u64>,
    pub(super) layout_capacity: Option<u64>,
    pub(super) layout_allocation: Option<u64>,
    pub(super) query03b: Option<u64>,
}
pub(super) const fn inputs() -> Inputs {
    Inputs {
        error: error_new_control_cost(),
        observe: common::observe(cancellation_token_control_cost(), error_new_control_cost()),
        len: standard::len_cost(),
        numeric: natural_representation_control_cost(),
        integer: integer_representation_control_cost(),
        normalization: rational_normalization_control_cost(),
        gcd: natural_gcd_control_cost(),
        loan: loan_control_costs::<u32>(),
        to_u64: checked_usize_to_u64_control_cost(),
        binary: checked_u64_binary_control_cost(),
        layout_new: buffer_layout_for_capacity_control_cost::<u32>(),
        layout_capacity: buffer_layout_capacity_control_cost::<u32>(),
        layout_allocation: buffer_layout_allocation_bytes_control_cost::<u32>(),
        query03b: two_buffer_query_control_cost(),
    }
}
pub(super) const fn std_split(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&mut [u32]>()),
            (1, size::<usize>()),
            (1, size::<Option<P2<'_>>>()),
        ],
        c,
    )
}
pub(super) const fn split_out(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (4, size::<&mut [u32]>()),
            (2, size::<&NaturalCapacity>()),
            (4, size::<usize>()),
            (2, size::<bool>()),
            (1, size::<Option<P2<'_>>>()),
            (2, size::<P2<'_>>()),
            (1, size::<Result<P2<'_>>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn split_workspace(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (10, size::<&mut [u32]>()),
            (2, size::<&NaturalCapacity>()),
            (6, size::<usize>()),
            (4, size::<bool>()),
            (3, size::<Option<P2<'_>>>()),
            (3, size::<P2<'_>>()),
            (1, size::<P4<'_>>()),
            (1, size::<Result<P4<'_>>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn owner_objects(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<Result<BudgetedBuffer<'_, u32, Building>>>()),
            (1, size::<BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<&mut BudgetedBuffer<'_, u32, Building>>()),
            (1, size::<LoanBuffer<'_, u32>>()),
            (1, size::<&BufferLayout<u32>>()),
            (2, size::<usize>()),
            (2, size::<&mut LoanBuffer<'_, u32>>()),
            (1, size::<&LoanBuffer<'_, u32>>()),
            (1, size::<Result<()>>()),
            (1, size::<bool>()),
            (1, size::<&mut [u32]>()),
        ],
        c,
    )
}
pub(super) const fn workspace(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&ResourceLedger>()),
            (2, size::<&IntegerRef<'_>>()),
            (2, size::<&mut [u32]>()),
            (4, size::<&NaturalCapacity>()),
            (1, size::<BufferLayout<u32>>()),
            (1, size::<CancellationToken<'_>>()),
            (1, owner_objects(&[])),
            (9, size::<&mut [u32]>()),
            (1, size::<Result<P4<'_>>>()),
            (1, size::<P4<'_>>()),
            (2, size::<Result<RationalRef<'_, '_>>>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn run(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&ResourceLedger>()),
            (3, size::<&IntegerRef<'_>>()),
            (1, size::<&NaturalRef<'_>>()),
            (4, size::<&NaturalCapacity>()),
            (2, size::<BufferLayout<u32>>()),
            (1, size::<CancellationToken<'_>>()),
            (1, owner_objects(&[])),
            (5, size::<&mut [u32]>()),
            (1, size::<Result<P2<'_>>>()),
            (1, size::<P2<'_>>()),
            (1, size::<Result<RationalRef<'_, '_>>>()),
            (1, size::<RationalRef<'_, '_>>()),
            (1, size::<&RationalRef<'_, '_>>()),
            (1, size::<&IntegerRef<'_>>()),
            (1, size::<&NaturalRef<'_>>()),
            (1, size::<LedgerSnapshot>()),
            (2, size::<u64>()),
            (1, size::<Option<u64>>()),
            (3, size::<bool>()),
            (3, size::<Result<Ordering>>()),
            (3, size::<Ordering>()),
            (1, size::<Error>()),
        ],
        c,
    )
}
pub(super) const fn round4(c: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (4, size::<&[u32]>()),
            (3, size::<IntegerSign>()),
            (1, size::<&CancellationState>()),
            (32, size::<u64>()),
            (1, size::<CancellationToken<'_>>()),
            (1, size::<Result<()>>()),
            (10, size::<usize>()),
            (1, size::<Option<u64>>()),
            (4, size::<Result<NaturalRef<'_>>>()),
            (4, size::<NaturalRef<'_>>()),
            (3, size::<Result<IntegerRef<'_>>>()),
            (3, size::<IntegerRef<'_>>()),
            (3, size::<&IntegerRef<'_>>()),
            (1, size::<&NaturalRef<'_>>()),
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
pub(super) const fn split_out_cost(l: &Inputs) -> Option<u64> {
    split_out(&[l.numeric, l.len, std_split(&[]), l.error])
}
pub(super) const fn split_workspace_cost(l: &Inputs) -> Option<u64> {
    split_workspace(&[l.numeric, l.len, std_split(&[]), l.error])
}
pub(super) const fn workspace_cost(l: &Inputs) -> Option<u64> {
    let loan = match &l.loan {
        Some(loan) => loan,
        None => return None,
    };
    workspace(&[
        l.normalization,
        Some(loan.fill),
        Some(loan.len),
        Some(loan.mut_slice),
        l.layout_capacity,
        split_workspace_cost(l),
        l.error,
    ])
}
pub(super) const fn run_cost(l: &Inputs) -> Option<u64> {
    let loan = match &l.loan {
        Some(loan) => loan,
        None => return None,
    };
    run(&[
        workspace_cost(l),
        l.normalization,
        l.integer,
        l.numeric,
        Some(loan.fill),
        Some(loan.len),
        Some(loan.mut_slice),
        l.layout_capacity,
        split_out_cost(l),
        l.layout_allocation,
        l.binary,
        l.error,
    ])
}
pub(super) const fn outer_children(l: &Inputs, business: Option<u64>) -> [Option<u64>; 15] {
    [
        completion::make_token(),
        l.observe,
        l.len,
        size::<usize>(),
        l.to_u64,
        l.binary,
        l.numeric,
        l.integer,
        l.normalization,
        l.layout_new,
        l.layout_allocation,
        l.query03b,
        business,
        completion::finish(completion::decide(l.observe)),
        l.error,
    ]
}
pub(super) const fn compute(l: &Inputs) -> Option<u64> {
    frame(&[], &[l.gcd, round4(&outer_children(l, run_cost(l)))])
}
/// 完整十四来源严格成功，E另加max(M+额外Loan,Krt)；固定O(1)，只供const，无分配或权限变化。
pub(super) const fn static_control() -> Option<u64> {
    compute(&inputs())
}
