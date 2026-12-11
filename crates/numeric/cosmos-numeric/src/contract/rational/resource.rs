//! 双owner、五真实阶段、失败优先及独立完整费用验证。
mod cost;
mod host;
mod phase_cost;
mod phase_reference;
mod phases;
mod reference;
mod run;
mod split;
mod workspace;
use crate::IntegerSign;
use cosmos_foundation::{CancellationState, ErrorCode, Result};
use cosmos_runtime::LedgerState;
use core::{cmp::Ordering, mem::size_of};
use host::{Out, after_run_cancel_round_trip, rational_round_trip};
fn code<T>(r: Result<T>, c: ErrorCode) {
    match r {
        Err(e) => {
            assert_eq!(e.code, c);
            assert_eq!((e.stage, e.input_index), (None, None));
        }
        Ok(_) => panic!("必须返回指定错误"),
    }
}
fn snapshot(out: &Out, arrays: u64, dout: u64, dscratch: u64, peak: u64, phase: bool) {
    let static_control = if phase {
        phase_reference::model()[6]
    } else {
        reference::model()[6]
    };
    assert_eq!(
        u128::from(out.1.exit),
        static_control + reference::runtime2()
    );
    assert_eq!(out.1.state, LedgerState::Sealed);
    assert_eq!(out.1.pending, 0);
    assert_eq!(out.1.used, out.1.exit);
    assert_eq!(
        out.1.borrowed,
        arrays + size_of::<CancellationState>() as u64
    );
    assert_eq!(out.1.limit, out.1.borrowed + out.1.exit + dout + dscratch);
    assert_eq!(out.1.high_water, out.1.borrowed + out.1.exit + peak);
}
#[test]
fn rational_remains_readable_after_true_scratch_release_and_final_seal() {
    let n = [2];
    let d = [8];
    let en = [1];
    let ed = [4];
    let state = CancellationState::new();
    let out = rational_round_trip(
        &n,
        IntegerSign::Negative,
        &d,
        IntegerSign::Negative,
        &en,
        IntegerSign::Positive,
        &ed,
        &state,
        0,
    )
    .unwrap();
    assert_eq!(out.0, Ok(Ordering::Equal));
    snapshot(&out, 16, 8, 16, 24, false);
    assert_eq!(out.1.reserved, out.1.limit);
    assert_eq!((n, d, en, ed), ([2], [8], [1], [4]));
    std::println!("RBF08K_SMALL {:?}", out.1);
    let n = [];
    let d = [8];
    let en = [];
    let ed = [1];
    let state = CancellationState::new();
    let out = rational_round_trip(
        &n,
        IntegerSign::Zero,
        &d,
        IntegerSign::Negative,
        &en,
        IntegerSign::Zero,
        &ed,
        &state,
        0,
    )
    .unwrap();
    assert_eq!(out.0, Ok(Ordering::Equal));
    snapshot(&out, 8, 8, 16, 24, false);
    std::println!("RBF08K_ZERO {:?}", out.1);
}
#[test]
fn two_allocations_have_distinct_budget_peaks_and_preserve_original_errors() {
    for (shortfall, peak) in [(1, 8), (17, 0)] {
        let n = [2];
        let d = [8];
        let en = [1];
        let ed = [4];
        let state = CancellationState::new();
        let out = rational_round_trip(
            &n,
            IntegerSign::Negative,
            &d,
            IntegerSign::Negative,
            &en,
            IntegerSign::Positive,
            &ed,
            &state,
            shortfall,
        )
        .unwrap();
        code(out.0, ErrorCode::BudgetExceeded);
        snapshot(&out, 16, 8, 16, peak, false);
        assert_eq!(out.1.reserved, out.1.limit - shortfall);
        std::println!("RBF08K_BUDGET shortfall={shortfall} {:?}", out.1);
    }
    for shortfall in [0, 1] {
        let n = [2];
        let d = [8];
        let en = [1];
        let ed = [4];
        let state = CancellationState::new();
        let out = after_run_cancel_round_trip(
            &n,
            IntegerSign::Negative,
            &d,
            IntegerSign::Negative,
            &en,
            IntegerSign::Positive,
            &ed,
            &state,
            shortfall,
        )
        .unwrap();
        code(
            out.0,
            if shortfall == 0 {
                ErrorCode::Cancelled
            } else {
                ErrorCode::BudgetExceeded
            },
        );
        snapshot(&out, 16, 8, 16, if shortfall == 0 { 24 } else { 8 }, false);
        std::println!("RBF08K_LATE shortfall={shortfall} {:?}", out.1);
    }
}
#[test]
fn five_real_phase_seams_release_storage_before_finish_and_preserve_iiv() {
    let n = [1];
    let mut d = [0; 65];
    d[64] = 1;
    let state = CancellationState::new();
    let out = phases::fill_round_trip(
        &n,
        IntegerSign::Positive,
        &d,
        IntegerSign::Positive,
        &state,
        0,
    )
    .unwrap();
    code(out.0, ErrorCode::Cancelled);
    snapshot(&out, 264, 264, 1040, 1304, true);
    std::println!("RBF08K_PHASE_FILL {:?}", out.1);
    for (run, name) in [
        (
            phases::after_gcd_round_trip
                as fn(
                    &[u32],
                    IntegerSign,
                    &[u32],
                    IntegerSign,
                    &CancellationState,
                    u64,
                ) -> Result<Out>,
            "after_gcd",
        ),
        (phases::after_numerator_round_trip, "after_numerator"),
        (phases::after_denominator_round_trip, "after_denominator"),
    ] {
        let n = [2];
        let d = [8];
        let state = CancellationState::new();
        let out = run(
            &n,
            IntegerSign::Negative,
            &d,
            IntegerSign::Negative,
            &state,
            0,
        )
        .unwrap();
        code(out.0, ErrorCode::Cancelled);
        snapshot(&out, 8, 8, 16, 24, true);
        std::println!("RBF08K_PHASE {name} {:?}", out.1);
    }
    let n = [5];
    let d = [2];
    let state = CancellationState::new();
    let out = phases::inexact_round_trip(
        &n,
        IntegerSign::Positive,
        &d,
        IntegerSign::Positive,
        &state,
        0,
    )
    .unwrap();
    code(out.0, ErrorCode::InternalInvariantViolation);
    snapshot(&out, 8, 8, 16, 24, true);
    std::println!("RBF08K_PHASE_INEXACT {:?}", out.1);
}
#[test]
fn independent_complete_host_frames_fourteen_sources_and_two_loan_composition() {
    let ordinary = reference::model();
    let phases = phase_reference::model();
    let l = cost::inputs();
    let actual = [
        cost::std_split(&[]),
        cost::split_out_cost(&l),
        cost::split_workspace_cost(&l),
        cost::workspace_cost(&l),
        cost::run_cost(&l),
        cost::round4(&[]),
        cost::compute(&l),
    ];
    for (a, e) in actual.into_iter().zip(ordinary) {
        assert_eq!(a.map(u128::from), Some(e));
    }
    for (a, e) in phase_cost::parents(&l)
        .into_iter()
        .chain([phase_cost::round2(&[]), phase_cost::compute(&l)])
        .zip(phases)
    {
        assert_eq!(a.map(u128::from), Some(e));
    }
    const C: Option<u64> = cost::static_control();
    const CP: Option<u64> = phase_cost::static_control();
    assert_eq!(C.map(u128::from), Some(ordinary[6]));
    assert_eq!(CP.map(u128::from), Some(phases[6]));
    for i in 0..14 {
        let mut l = cost::inputs();
        match i {
            0 => l.error = None,
            1 => l.observe = None,
            2 => l.len = None,
            3 => l.numeric = None,
            4 => l.integer = None,
            5 => l.normalization = None,
            6 => l.gcd = None,
            7 => l.loan = None,
            8 => l.to_u64 = None,
            9 => l.binary = None,
            10 => l.layout_new = None,
            11 => l.layout_capacity = None,
            12 => l.layout_allocation = None,
            13 => l.query03b = None,
            _ => unreachable!(),
        }
        assert_eq!(cost::compute(&l), None, "普通来源{i}");
        assert_eq!(phase_cost::compute(&l), None, "阶段来源{i}");
    }
    for (f, count) in [
        (cost::split_out as fn(&[Option<u64>]) -> Option<u64>, 4),
        (cost::split_workspace, 4),
        (cost::workspace, 7),
        (cost::run, 12),
        (cost::round4, 15),
        (phase_cost::fill, 4),
        (phase_cost::after_gcd, 12),
        (phase_cost::after_numerator, 12),
        (phase_cost::after_denominator, 12),
        (phase_cost::inexact, 11),
        (phase_cost::round2, 15),
    ] {
        for i in 0..count {
            let mut c = std::vec![Some(100000);count];
            c[i] = None;
            assert_eq!(f(&c), None);
        }
        let held = f(&[]).unwrap();
        assert_eq!(f(&[Some(u64::MAX - held)]), Some(u64::MAX));
        assert_eq!(f(&[Some(u64::MAX - held + 1)]), None);
    }
    let extra = core::mem::size_of::<cosmos_memory::LoanBuffer<'_, u32>>() as u64;
    let m = cosmos_runtime::two_buffer_control_cost::<u32>().unwrap();
    let k = cosmos_runtime::resource_entry_control_cost::<u32>().unwrap();
    let m2 = cosmos_foundation::checked::checked_add(m, extra).unwrap();
    assert_eq!(u128::from(m2), u128::from(m) + u128::from(extra));
    assert_eq!(u128::from(m2.max(k)), reference::runtime2());
    assert_eq!(cosmos_foundation::checked::checked_add(u64::MAX, extra), None);
    let c = crate::NaturalCapacity::for_max_bits(1).unwrap();
    let mut short = [9; 1];
    code(
        split::split_rational_outputs(&mut short, &c, &c),
        ErrorCode::InternalInvariantViolation,
    );
    assert_eq!(short, [9]);
    let mut long = [9; 3];
    code(
        split::split_rational_outputs(&mut long, &c, &c),
        ErrorCode::InternalInvariantViolation,
    );
    assert_eq!(long, [9; 3]);
    let mut short = [9; 3];
    code(
        split::split_rational_workspace(&mut short, &c, &c),
        ErrorCode::InternalInvariantViolation,
    );
    assert_eq!(short, [9; 3]);
    let mut long = [9; 5];
    code(
        split::split_rational_workspace(&mut long, &c, &c),
        ErrorCode::InternalInvariantViolation,
    );
    assert_eq!(long, [9; 5]);
    std::println!(
        "RBF08K_HOST_COST ordinary={ordinary:?} phases={phases:?} M={m} loan_extra={extra} M2={m2} K={k} Runtime2={} E={} E_phase={}",
        reference::runtime2(),
        ordinary[6] + reference::runtime2(),
        phases[6] + reference::runtime2()
    );
}
