//! 独立u128按参数/局部/完整返回重建普通宿主，不读取本包新宿主报价。
use super::host::Out;
use crate::cost::{
    contract::reference::{frame, model as old_model, s},
    rational_normalization_contract::reference::model as normalization_model,
};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef};
use cosmos_foundation::{
    CancellationState, CancellationToken, Result, checked_u64_binary_control_cost,
    checked_usize_to_u64_control_cost, error_new_control_cost,
};
use cosmos_memory::{
    BufferLayout, Building, LoanBuffer, buffer_layout_allocation_bytes_control_cost,
    buffer_layout_capacity_control_cost, buffer_layout_for_capacity_control_cost,
    loan_control_costs, two_buffer_query_control_cost,
};
use cosmos_runtime::{
    BudgetedBuffer, LedgerSnapshot, ResourceLedger, resource_entry_control_cost,
    two_buffer_control_cost,
};
use core::cmp::Ordering;
pub(super) fn completion() -> [u128; 2] {
    let old = old_model();
    let token = frame(
        &[s::<&CancellationState>()],
        &[s::<Option<&CancellationState>>()],
        s::<CancellationToken<'_>>(),
        false,
        &[],
    );
    let decide = frame(
        &[s::<Result<Ordering>>(), s::<CancellationToken<'_>>()],
        &[s::<Ordering>(), s::<Result<()>>()],
        s::<Result<Ordering>>(),
        true,
        &[old.observe],
    );
    let finished = frame(
        &[
            s::<&ResourceLedger>(),
            s::<Result<Ordering>>(),
            s::<CancellationToken<'_>>(),
        ],
        &[
            s::<Result<()>>(),
            s::<LedgerSnapshot>(),
            s::<Result<Ordering>>(),
        ],
        s::<Out>(),
        true,
        &[decide],
    );
    [token, finished]
}
pub(super) fn owner_objects() -> u128 {
    s::<Result<BudgetedBuffer<'_, u32, Building>>>()
        + s::<BudgetedBuffer<'_, u32, Building>>()
        + s::<&mut BudgetedBuffer<'_, u32, Building>>()
        + s::<LoanBuffer<'_, u32>>()
        + s::<&BufferLayout<u32>>()
        + 2 * s::<usize>()
        + 2 * s::<&mut LoanBuffer<'_, u32>>()
        + s::<&LoanBuffer<'_, u32>>()
        + s::<Result<()>>()
        + s::<bool>()
        + s::<&mut [u32]>()
}
pub(super) fn round_model(ordinary: bool, children: &[u128]) -> u128 {
    let ranges = if ordinary { 4 } else { 2 };
    let integers = if ordinary { 3 } else { 2 };
    let locals64 = if ordinary { 31 } else { 27 };
    let usizes = if ordinary { 10 } else { 8 };
    frame(
        &[
            ranges * s::<&[u32]>(),
            integers * s::<IntegerSign>(),
            s::<&CancellationState>(),
            s::<u64>(),
        ],
        &[
            s::<CancellationToken<'_>>(),
            s::<Result<()>>(),
            locals64 * s::<u64>(),
            usizes * s::<usize>(),
            s::<Option<u64>>(),
            ranges * s::<Result<NaturalRef<'_>>>(),
            ranges * s::<NaturalRef<'_>>(),
            integers * s::<Result<IntegerRef<'_>>>(),
            integers * s::<IntegerRef<'_>>(),
            integers * s::<&IntegerRef<'_>>(),
            if ordinary { s::<&NaturalRef<'_>>() } else { 0 },
            s::<
                Result<(
                    NaturalCapacity,
                    NaturalCapacity,
                    NaturalCapacity,
                    NaturalCapacity,
                )>,
            >(),
            s::<(
                NaturalCapacity,
                NaturalCapacity,
                NaturalCapacity,
                NaturalCapacity,
            )>(),
            4 * s::<NaturalCapacity>(),
            4 * s::<&NaturalCapacity>(),
            2 * s::<Result<BufferLayout<u32>>>(),
            2 * s::<BufferLayout<u32>>(),
            2 * s::<&BufferLayout<u32>>(),
            s::<Result<u64>>(),
            s::<bool>(),
            s::<Result<ResourceLedger>>(),
            s::<ResourceLedger>(),
            s::<&ResourceLedger>(),
            s::<Result<Ordering>>(),
            s::<Out>(),
        ],
        s::<Result<Out>>(),
        true,
        children,
    )
}
pub(super) fn outer_children(business: u128) -> [u128; 15] {
    let old = old_model();
    let n = normalization_model();
    let c = completion();
    [
        c[0],
        old.observe,
        old.standard[2],
        s::<usize>(),
        checked_usize_to_u64_control_cost().unwrap() as u128,
        checked_u64_binary_control_cost().unwrap() as u128,
        old.all,
        n.sources[10],
        n.all,
        buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,
        buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
        two_buffer_query_control_cost().unwrap() as u128,
        business,
        c[1],
        error_new_control_cost().unwrap() as u128,
    ]
}
pub(super) fn runtime2() -> u128 {
    let m = two_buffer_control_cost::<u32>().unwrap() as u128;
    let k = resource_entry_control_cost::<u32>().unwrap() as u128;
    let m2 = m + s::<LoanBuffer<'_, u32>>();
    assert!(m2 <= u64::MAX as u128);
    m2.max(k)
}
pub(super) fn model() -> [u128; 7] {
    let old = old_model();
    let n = normalization_model();
    let loan = loan_control_costs::<u32>().unwrap();
    let error = error_new_control_cost().unwrap() as u128;
    let std_split = s::<&mut [u32]>() + s::<usize>() + s::<Option<(&mut [u32], &mut [u32])>>();
    let split_out = frame(
        &[s::<&mut [u32]>(), 2 * s::<&NaturalCapacity>()],
        &[
            3 * s::<&mut [u32]>(),
            4 * s::<usize>(),
            2 * s::<bool>(),
            s::<Option<(&mut [u32], &mut [u32])>>(),
            2 * s::<(&mut [u32], &mut [u32])>(),
        ],
        s::<Result<(&mut [u32], &mut [u32])>>(),
        true,
        &[old.all, old.standard[2], std_split, error],
    );
    let split_workspace = frame(
        &[s::<&mut [u32]>(), 2 * s::<&NaturalCapacity>()],
        &[
            9 * s::<&mut [u32]>(),
            6 * s::<usize>(),
            4 * s::<bool>(),
            3 * s::<Option<(&mut [u32], &mut [u32])>>(),
            3 * s::<(&mut [u32], &mut [u32])>(),
            s::<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>(),
        ],
        s::<Result<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>>(),
        true,
        &[old.all, old.standard[2], std_split, error],
    );
    let workspace = frame(
        &[
            s::<&ResourceLedger>(),
            2 * s::<&IntegerRef<'_>>(),
            2 * s::<&mut [u32]>(),
            4 * s::<&NaturalCapacity>(),
            s::<BufferLayout<u32>>(),
            s::<CancellationToken<'_>>(),
        ],
        &[
            owner_objects(),
            9 * s::<&mut [u32]>(),
            s::<Result<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>>(),
            s::<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>(),
            s::<Result<RationalRef<'_, '_>>>(),
        ],
        s::<Result<RationalRef<'_, '_>>>(),
        true,
        &[
            n.all,
            loan.fill as u128,
            loan.len as u128,
            loan.mut_slice as u128,
            buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
            split_workspace,
            error,
        ],
    );
    let run = frame(
        &[
            s::<&ResourceLedger>(),
            3 * s::<&IntegerRef<'_>>(),
            s::<&NaturalRef<'_>>(),
            4 * s::<&NaturalCapacity>(),
            2 * s::<BufferLayout<u32>>(),
            s::<CancellationToken<'_>>(),
        ],
        &[
            owner_objects(),
            5 * s::<&mut [u32]>(),
            s::<Result<(&mut [u32], &mut [u32])>>(),
            s::<(&mut [u32], &mut [u32])>(),
            s::<Result<RationalRef<'_, '_>>>(),
            s::<RationalRef<'_, '_>>(),
            s::<&RationalRef<'_, '_>>(),
            s::<&IntegerRef<'_>>(),
            s::<&NaturalRef<'_>>(),
            s::<LedgerSnapshot>(),
            2 * s::<u64>(),
            s::<Option<u64>>(),
            3 * s::<bool>(),
            2 * s::<Result<Ordering>>(),
            3 * s::<Ordering>(),
        ],
        s::<Result<Ordering>>(),
        true,
        &[
            workspace,
            n.all,
            n.sources[10],
            old.all,
            loan.fill as u128,
            loan.len as u128,
            loan.mut_slice as u128,
            buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
            split_out,
            buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
            checked_u64_binary_control_cost().unwrap() as u128,
            error,
        ],
    );
    [
        std_split,
        split_out,
        split_workspace,
        workspace,
        run,
        round_model(true, &[]),
        round_model(true, &outer_children(run)),
    ]
}
