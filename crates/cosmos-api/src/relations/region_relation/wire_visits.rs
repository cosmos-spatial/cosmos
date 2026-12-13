//! 沿原始来源读取自持的线面经过。所有编号仅属于本次报告。
use super::{CancellationToken, RegionRef, Result, size_of};
use crate::{MeasureCost, RegionPieceComponents, WireLength, WireLengthScope, WireSet, WireSourceVisit};
use core::ops::Range;
use cosmos_region_boundary_checker::{PublishedWireVisitReport, published_wire_visits};

/// 一份精确几何可供多个经过读取。释放输入后仍持有本次全部材料片和端点归属。
pub struct WireVisitReport(pub(crate) PublishedWireVisitReport);

impl WireVisitReport {
    pub fn source_count(&self) -> usize { self.0.source_count() }
    pub fn contour_count(&self) -> usize { self.0.contour_count() }

    /// O(1) 读本报告一条原轮廓的展平来源范围及开闭声明。
    pub fn contour(&self, i: usize) -> Option<(Range<usize>, crate::ContourClosure)> { self.0.contour(i) }

    /// O(log(C+1)) 恢复所属轮廓、局部片号和同轮廓邻接，C 为轮廓数。
    pub fn source(&self, id: usize) -> Option<crate::WireSource> { self.0.source(id) }
    pub fn wire_edge_count(&self) -> usize { self.0.wire_edge_count() }
    /// 按规范线边及来源切口分段后的行数。重走不增加相同规范行的计数。
    pub fn row_count(&self) -> usize { self.0.row_count() }
    /// 按来源实际经过次数计入的总行数。
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn piece_count(&self) -> usize { self.0.piece_count() }
    pub fn interior_count(&self) -> usize { self.0.interior_count() }
    pub fn closed_count(&self) -> usize { self.0.closed_count() }
    pub fn hole_count(&self) -> usize { self.0.hole_count() }

    /// O(1) 查同次报告的左侧开分量、闭分量和右侧补集。
    pub fn piece(&self, i: usize) -> Option<RegionPieceComponents> { self.0.piece(i) }

    /// O(1) 读展平来源的连续经过范围。无此来源时返回 None。
    pub fn source_range(&self, id: usize) -> Option<Range<usize>> { self.0.source_range(id) }

    /// O(log(J+1)) 读沿原方向的曲段和端点归属，J 为来源声明数。越界返回 None。
    pub fn get(&self, i: usize) -> Option<WireSourceVisit<'_>> { self.0.get(i) }
}

/// @brief 按线集的展平来源顺序返回其在普通或代数材料上的有向经过。
/// @pre 两份输入同一坐标系，均允许空。原线集的辅助切口可能进一步分行。
/// @post 开部与两端各有归属。相反方向重走交换端点和共边材料侧，弧向同时反转。
/// @complexity 材料连通、线面共同排列及来源核验，另计 J 条声明的 O(J log(J+1)) 排序。
/// @thread_safety 同步只读，结果独立于输入。失败无部分交付。
pub fn trace_wire_visits<'a>(wire: &WireSet, region: impl Into<RegionRef<'a>>) -> Result<WireVisitReport> {
    trace_wire_visits_with_cancel(wire, region, CancellationToken::empty())
}

/// 可取消版。构造和核验阶段均观察取消，移交前最后核对。
pub fn trace_wire_visits_with_cancel<'a>(
    wire: &WireSet, region: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
) -> Result<WireVisitReport> {
    with_outer(wire, region.into(), cancel, 0)
}

pub(crate) fn with_outer(
    wire: &WireSet, region: RegionRef<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<WireVisitReport> {
    let control = size_of::<(
        [&WireSet; 4], [RegionRef<'_>; 6], [CancellationToken<'_>; 4],
        [Result<WireVisitReport>; 4], [Result<PublishedWireVisitReport>; 3], [u64; 4],
    )>();
    let fixed = outer.checked_add(control as u64)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))?;
    published_wire_visits(&wire.0, region.published(), cancel, fixed).map(WireVisitReport)
}

impl WireVisitReport {
    /// @brief 按本报告实际经过的半开行范围累计选中开段的解析长度。
    /// @pre 分量编号须取自当前报告。允许空范围和跨来源的范围，行间不补连接线。
    /// @post 重走每次计正长，点接触计零。区间宽度至多 2^-width_bits nm。
    /// @complexity 每轮按实际经过次数二分读取，另计选中片的积分和精确位长。
    /// @thread_safety 同步借用本报告，结果自持。失败不返回部分长度。
    pub fn measure_length(&self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(rows, scope, width_bits, CancellationToken::empty())
    }

    /// 取消优先于范围检查，空范围仍校验分量编号。
    pub fn measure_length_with_cancel(
        &self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<WireLength> {
        self.measure_length_with_cost(rows, scope, width_bits, cancel).map(|(length, _)| length)
    }

    /// edge_count 为请求范围的行数，含未入选行。读入费用只含自持报告与本次取消状态。
    pub fn measure_length_with_cost(
        &self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(WireLength, MeasureCost)> {
        self.measure_with_outer(rows, scope, width_bits, cancel, 0)
    }

    pub(crate) fn measure_with_outer(
        &self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32,
        cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(WireLength, MeasureCost)> {
        let local = size_of::<(
            [&Self; 5], [Range<usize>; 5], [WireLengthScope; 5], [u32; 5], [CancellationToken<'_>; 5],
            [Result<(WireLength, MeasureCost)>; 5], [Result<WireLength>; 4], [u64; 4],
        )>() + size_of::<Self>() - size_of::<PublishedWireVisitReport>();
        let fixed = outer.checked_add(local as u64)
            .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))?;
        self.0.measure_length(rows, scope, width_bits, cancel, fixed)
    }
}
