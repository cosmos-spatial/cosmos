//! 自持报告上的连续行程。原始输入可释放，目录和所有编号始终属于同一报告。
use super::{CancellationToken, Result, WireSourceRun, WireVisitReport, size_of, wire_junction::DirectedRows};
use crate::{MeasureCost, WireLength, WireLocationScope, WireRunMembership};
use cosmos_region_boundary_checker::{PublishedWireSourceRuns, PublishedWireVisitReport};

/// 单条原轮廓上符合指定材料位置的极大连续部分。仅借用本次报告。
pub struct WireVisitRuns<'a> {
    report: &'a WireVisitReport,
    runs: PublishedWireSourceRuns<'a>,
}

fn control(outer: u64, local: usize) -> Result<u64> {
    let extra = local + size_of::<WireVisitReport>() - size_of::<PublishedWireVisitReport>();
    outer.checked_add(extra as u64)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))
}

impl WireVisitReport {
    /// @brief 在一条原轮廓上提取极大连续部分，按沿途首次遇到的顺序编号。
    /// @pre 轮廓、开材料、闭材料或补集分量号取自此报告。越界报 ResultIndexOutOfRange。
    /// @post 仅声明闭合时首尾相接。接缝入选时所属项排在首位。重走各按参数位置区分。
    /// @complexity 轮廓 N 行，J 条来源声明，R 项。时间 O(N log(J+1))，目录 O(R)，额外常数空间。
    /// @thread_safety 同步只读，失败无部分目录。
    pub fn runs(&self, contour: usize, scope: WireLocationScope) -> Result<WireVisitRuns<'_>> {
        self.runs_with_cancel(contour, scope, CancellationToken::empty())
    }

    /// 可取消版。校验编号之前、扫描及核验期间和交付前检查取消。
    pub fn runs_with_cancel(
        &self, contour: usize, scope: WireLocationScope, cancel: CancellationToken<'_>,
    ) -> Result<WireVisitRuns<'_>> {
        self.runs_with_outer(contour, scope, cancel, 0)
    }

    pub(crate) fn runs_with_outer(
        &self, contour: usize, scope: WireLocationScope, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<WireVisitRuns<'_>> {
        let local = size_of::<(
            [&Self; 5], [Result<WireVisitRuns<'_>>; 5], [WireLocationScope; 5],
            [usize; 5], [CancellationToken<'_>; 5], [u64; 4],
        )>();
        let runs = self.0.runs(contour, scope, cancel, control(outer, local)?)?;
        Ok(WireVisitRuns { report: self, runs })
    }
}

impl<'a> WireVisitRuns<'a> {
    pub fn report(&self) -> &'a WireVisitReport { self.report }
    pub fn len(&self) -> usize { self.runs.len() }
    pub fn is_empty(&self) -> bool { self.runs.is_empty() }
    /// 当前轮廓在报告中的半开经过范围。即使没有入选项，范围仍含轮廓的全部经过。
    pub fn rows(&self) -> core::ops::Range<usize> { self.runs.rows() }

    /// O(1) 读取正长部分。孤点按接点读取，另计来源和轮廓二分。越界返回 None。
    /// 跨缝时先读尾部再读首部，仅接缝点入选时省略空的后半范围。
    pub fn get(&self, i: usize) -> Option<WireSourceRun<'_>> {
        self.report.run_at(&self.runs, i)
    }

    /// 以报告全局经过号反查起点、开部和终点，O(log(R+1)) 时间，常数空间。
    /// 不在本轮廓内返回 None。属于本轮廓时，三个位置各自可缺。
    pub fn membership(&self, row: usize) -> Option<WireRunMembership> {
        self.runs.membership(row)
    }

    /// @brief 量测第 index 项的行程长度。重走计正长，孤点精确为零。
    /// @post 跨缝两段共同验宽，结果自持，宽度至多 2^-width_bits nm。越界或失败无结果。
    /// @complexity 每轮按本项正长行数逐行二分读取，另计解析积分、位长和细化轮次。
    /// @thread_safety 同步只读借用目录和报告，独占本次暂存。
    pub fn measure_length(&self, index: usize, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(index, width_bits, CancellationToken::empty())
    }

    /// 取消优先于项号检查，移交前再次检查。
    pub fn measure_length_with_cancel(
        &self, index: usize, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<WireLength> {
        self.measure_length_with_cost(index, width_bits, cancel).map(|(v, _)| v)
    }

    /// 同时给出本次量测成本。edge_count 为本项正长经过数。
    pub fn measure_length_with_cost(
        &self, index: usize, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(WireLength, MeasureCost)> {
        self.measure_with_outer(index, width_bits, cancel, 0)
    }

    pub(crate) fn measure_with_outer(
        &self, index: usize, width_bits: u32, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(WireLength, MeasureCost)> {
        let local = size_of::<(
            [&Self; 5], [Result<(WireLength, MeasureCost)>; 5], [Result<WireLength>; 4],
            [usize; 5], [u32; 5], [CancellationToken<'_>; 5], [u64; 4],
        )>() + size_of::<Self>() - size_of::<PublishedWireSourceRuns<'_>>();
        self.runs.measure_length(index, width_bits, cancel, control(outer, local)?)
    }

    pub(crate) fn allocation_bytes(&self) -> u64 { self.runs.allocation_bytes() }
}
