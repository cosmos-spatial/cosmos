//! 原序线面经过报告只移交一次，曲段和索引不会拆给其他槽。
use crate::{CancellationToken, RegionRef, Result, WireSet, WireVisitReport};

/// 两份输入已从外层账移交。三个原生阶段均计入同一取消状态。
pub fn trace_wire_visits(
    wire: &WireSet, region: RegionRef<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<WireVisitReport> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::region_relation::wire_visits::with_outer(wire, region, cancel, outer)
}

/// 六个可选缓冲的实际动态费用，含控制，报告本体在槽内。
pub fn wire_visit_allocation_bytes(report: &WireVisitReport) -> Result<u64> {
    report.0.allocation_bytes()
}

/// 只转交本次自持报告及同一取消状态，报告在量测后仍可读取。
pub fn measure_wire_visits(
    report: &WireVisitReport, rows: core::ops::Range<usize>, scope: crate::WireLengthScope,
    width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::WireLength> {
    let outer = super::with_state_covered(outer, cancel)?;
    report.measure_with_outer(rows, scope, width_bits, cancel, outer).map(|(v, _)| v)
}

/// 报告与取消状态各由内层建表账覆盖一次。目录只在报告借用期间存活。
pub fn wire_runs<'a>(
    report: &'a WireVisitReport, contour: usize, scope: crate::WireLocationScope, outer: u64,
    cancel: CancellationToken<'_>,
) -> Result<crate::WireVisitRuns<'a>> {
    report.runs_with_outer(contour, scope, cancel, super::with_state_covered(outer, cancel)?)
}

/// 批量转换时目录仍然存活，按实获字节与输出暂存同时计量。
pub fn wire_runs_allocation_bytes(runs: &crate::WireVisitRuns<'_>) -> u64 {
    runs.allocation_bytes()
}

/// 量测期间内层计入报告、临时目录、取消状态。返回的长度不依赖目录。
pub fn measure_wire_run(
    runs: &crate::WireVisitRuns<'_>, index: usize, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::WireLength> {
    let outer = super::with_state_covered(outer, cancel)?;
    runs.measure_with_outer(index, width_bits, cancel, outer).map(|(v, _)| v)
}
