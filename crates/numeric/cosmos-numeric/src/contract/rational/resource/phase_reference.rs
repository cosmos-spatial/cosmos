//! 五阶段独立u128；保留跨段商、完整聚合、双owner和全部返回，不读取新阶段报价。
use super::reference;
use crate::cost::{
    contract::reference::{frame, model as old_model, s},
    rational_normalization_contract::reference::model as normalization_model,
};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef};
use cosmos_foundation::{CancellationState, CancellationToken, Result, error_new_control_cost};
use cosmos_memory::{
    BufferLayout, Building, LoanBuffer, buffer_layout_capacity_control_cost, loan_control_costs,
};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::cmp::Ordering;
pub(super) fn model() -> [u128; 7] {
    let old = old_model();
    let n = normalization_model();
    let ordinary = reference::model();
    let loan = loan_control_costs::<u32>().unwrap();
    let error = error_new_control_cost().unwrap() as u128;
    let parameters = [
        s::<&ResourceLedger>(),
        2 * s::<&IntegerRef<'_>>(),
        4 * s::<&NaturalCapacity>(),
        2 * s::<BufferLayout<u32>>(),
        s::<&CancellationState>(),
        s::<CancellationToken<'_>>(),
    ];
    let partitions = 8 * s::<&mut [u32]>()
        + s::<Result<(&mut [u32], &mut [u32])>>()
        + s::<(&mut [u32], &mut [u32])>()
        + s::<Result<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>>()
        + s::<(&mut [u32], &mut [u32], &mut [u32], &mut [u32])>();
    let prefix = 2 * s::<Result<()>>()
        + 7 * s::<&[u32]>()
        + 3 * s::<IntegerSign>()
        + s::<(IntegerSign, IntegerSign)>()
        + 3 * s::<&NaturalRef<'_>>()
        + 4 * s::<&mut [u32]>()
        + s::<Result<NaturalRef<'_>>>()
        + s::<NaturalRef<'_>>()
        + s::<usize>()
        + s::<bool>();
    let initialized = 2 * reference::owner_objects() + partitions;
    let seam = [
        n.all,
        n.sources[12],
        n.sources[10],
        old.all,
        old.observe,
        loan.fill as u128,
        loan.len as u128,
        loan.mut_slice as u128,
        buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
        ordinary[1],
        ordinary[2],
        error,
    ];
    let after_gcd = frame(
        &parameters,
        &[
            initialized,
            prefix,
            2 * s::<&mut [u32]>(),
            s::<Result<NaturalRef<'_>>>(),
        ],
        s::<Result<Ordering>>(),
        true,
        &seam,
    );
    let after_numerator = frame(
        &parameters,
        &[
            initialized,
            prefix,
            4 * s::<&mut [u32]>(),
            2 * s::<Result<NaturalRef<'_>>>(),
            s::<NaturalRef<'_>>(),
        ],
        s::<Result<Ordering>>(),
        true,
        &seam,
    );
    let after_denominator = frame(
        &parameters,
        &[
            initialized,
            prefix,
            4 * s::<&mut [u32]>(),
            2 * s::<Result<NaturalRef<'_>>>(),
            2 * s::<NaturalRef<'_>>(),
            s::<&NaturalRef<'_>>(),
            s::<&[u32]>(),
            s::<usize>(),
            s::<bool>(),
            s::<Result<IntegerRef<'_>>>(),
        ],
        s::<Result<Ordering>>(),
        true,
        &seam,
    );
    let inexact = frame(
        &[
            s::<&ResourceLedger>(),
            2 * s::<&IntegerRef<'_>>(),
            4 * s::<&NaturalCapacity>(),
            2 * s::<BufferLayout<u32>>(),
            s::<CancellationToken<'_>>(),
        ],
        &[
            initialized,
            2 * s::<Result<()>>(),
            6 * s::<&[u32]>(),
            2 * s::<&NaturalRef<'_>>(),
            2 * s::<&mut [u32]>(),
            s::<Result<NaturalRef<'_>>>(),
        ],
        s::<Result<Ordering>>(),
        true,
        &[
            n.all,
            n.sources[10],
            old.all,
            old.observe,
            loan.fill as u128,
            loan.len as u128,
            loan.mut_slice as u128,
            buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
            ordinary[1],
            ordinary[2],
            error,
        ],
    );
    let a0 = s::<Result<BudgetedBuffer<'_, u32, Building>>>()
        + s::<BudgetedBuffer<'_, u32, Building>>()
        + s::<&mut BudgetedBuffer<'_, u32, Building>>()
        + s::<LoanBuffer<'_, u32>>()
        + s::<&BufferLayout<u32>>()
        + 2 * s::<usize>()
        + s::<&mut LoanBuffer<'_, u32>>()
        + s::<&LoanBuffer<'_, u32>>()
        + s::<Result<()>>()
        + s::<bool>();
    let partial = s::<Result<BudgetedBuffer<'_, u32, Building>>>()
        + s::<BudgetedBuffer<'_, u32, Building>>()
        + s::<&mut BudgetedBuffer<'_, u32, Building>>()
        + s::<LoanBuffer<'_, u32>>()
        + s::<&BufferLayout<u32>>()
        + 3 * s::<usize>()
        + s::<bool>()
        + 2 * s::<&mut LoanBuffer<'_, u32>>()
        + 2 * s::<&LoanBuffer<'_, u32>>()
        + s::<Result<()>>();
    let fill = frame(
        &[
            s::<&ResourceLedger>(),
            2 * s::<BufferLayout<u32>>(),
            s::<&CancellationState>(),
            s::<CancellationToken<'_>>(),
        ],
        &[a0, partial],
        s::<Result<Ordering>>(),
        true,
        &[
            loan.fill as u128,
            loan.len as u128,
            buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
            error,
        ],
    );
    let peak = [fill, after_gcd, after_numerator, after_denominator, inexact]
        .into_iter()
        .max()
        .unwrap();
    [
        fill,
        after_gcd,
        after_numerator,
        after_denominator,
        inexact,
        reference::round_model(false, &[]),
        reference::round_model(false, &reference::outer_children(peak)),
    ]
}
