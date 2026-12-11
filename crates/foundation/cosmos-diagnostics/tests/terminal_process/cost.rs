//! 具名宿主完整控制报价及独立u128复核；查询构造表仅const求值。

use core::mem::size_of;
use cosmos_foundation::{Error, Result, error_new_control_cost, checked_u64_binary_control_cost};
use cosmos_runtime::{ResourceLedger, LedgerSnapshot, LedgerState};
use cosmos_diagnostics::{TerminalFailureFacts, ReportOutcome, Resource, LedgerStateFact,
    SnapshotMoment, NumberFact, Cleanup, terminal_failure_report_control_cost};
use super::{resource::MechanismHostOutput, fixture_error::FixtureError};

const fn s<T>() -> Option<u64> {
    let value = size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

const fn add(terms: &[Option<u64>]) -> Option<u64> {
    let mut total = 0u64;
    let mut index = 0;
    while index < terms.len() {
        let Some(value) = terms[index] else { return None; };
        let Some(next) = total.checked_add(value) else { return None; };
        total = next;
        index += 1;
    }
    Some(total)
}

const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut largest = 0;
    let mut index = 0;
    while index < terms.len() {
        let Some(value) = terms[index] else { return None; };
        if value > largest { largest = value; }
        index += 1;
    }
    Some(largest)
}

/// H对应run_admitted：比准备表另计三Err匹配Error、Ok(value)u64及
/// Ok(value)完整ResourceLedger绑定；不因移动或分支互斥减去源码对象。
pub const fn host_held() -> Option<u64> {
    add(&[
        s::<TerminalFailureFacts>(),
        s::<Error>(), s::<Error>(), s::<Error>(), s::<Error>(), s::<Error>(),
        s::<Option<u64>>(), s::<Option<u64>>(),
        s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(), s::<u64>(),
        s::<Result<u64>>(), s::<Result<ResourceLedger>>(),
        s::<ResourceLedger>(), s::<ResourceLedger>(), s::<&ResourceLedger>(),
        s::<&TerminalFailureFacts>(), s::<ReportOutcome>(), s::<Result<()>>(),
        s::<LedgerSnapshot>(), s::<LedgerState>(), s::<LedgerStateFact>(),
        s::<SnapshotMoment>(), s::<NumberFact>(), s::<NumberFact>(), s::<Cleanup>(),
        s::<Resource>(), s::<MechanismHostOutput>(), s::<Result<MechanismHostOutput>>(),
    ])
}

const HOST_STATIC: Option<u64> = add(&[host_held(), maximum(&[
    terminal_failure_report_control_cost(), checked_u64_binary_control_cost(), error_new_control_cost(),
])]);

pub const fn host_static_control_cost() -> Option<u64> { HOST_STATIC }

pub fn verify() -> core::result::Result<(), FixtureError> {
    fn n<T>() -> u128 { size_of::<T>() as u128 }
    let held = n::<TerminalFailureFacts>() + 5 * n::<Error>() + 2 * n::<Option<u64>>()
        + 6 * n::<u64>() + n::<Result<u64>>() + n::<Result<ResourceLedger>>()
        + 2 * n::<ResourceLedger>() + n::<&ResourceLedger>() + n::<&TerminalFailureFacts>()
        + n::<ReportOutcome>() + n::<Result<()>>() + n::<LedgerSnapshot>()
        + n::<LedgerState>() + n::<LedgerStateFact>() + n::<SnapshotMoment>()
        + 2 * n::<NumberFact>() + n::<Cleanup>() + n::<Resource>()
        + n::<MechanismHostOutput>() + n::<Result<MechanismHostOutput>>();
    if host_held().map(u128::from) != Some(held) { return Err(FixtureError::Cost); }
    let sources = [terminal_failure_report_control_cost(), checked_u64_binary_control_cost(), error_new_control_cost()];
    let mut peak = 0u128;
    for source in sources { peak = peak.max(source.ok_or(FixtureError::Cost)? as u128); }
    if host_static_control_cost().map(u128::from) != Some(held + peak) { return Err(FixtureError::Cost); }
    for index in 0..sources.len() {
        let mut changed = sources;
        changed[index] = None;
        if maximum(&changed).is_some() { return Err(FixtureError::Cost); }
        changed[index] = Some(1_000_000 + index as u64);
        if maximum(&changed) != Some(1_000_000 + index as u64) { return Err(FixtureError::Cost); }
    }
    if add(&[Some(u64::MAX), Some(1)]).is_some() { return Err(FixtureError::Cost); }
    println!("mechanism-host H={held} static={} Facts={} Resource={}", held + peak,
        size_of::<TerminalFailureFacts>(), size_of::<Resource>());
    Ok(())
}
