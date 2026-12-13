use super::{CancellationToken, RegionConnectivity, Result, size_of};
use crate::WireSet;
use cosmos_region_boundary_checker::{PublishedRegionConnectivity, PublishedWireSourcePartition, trace_wire_sources};
pub use cosmos_region_boundary_checker::WireSourceSpan;

/// 沿规范线边和有向来源子区间读取的材料分段。
pub struct WireSourcePartition<'a> {
    connectivity: &'a RegionConnectivity<'a>,
    wire: &'a WireSet,
    index: PublishedWireSourcePartition<'a>,
}

impl<'a> WireSourcePartition<'a> {
    pub fn connectivity(&self) -> &'a RegionConnectivity<'a> { self.connectivity }
    pub fn wire(&self) -> &'a WireSet { self.wire }
    pub fn len(&self) -> usize { self.index.len() }
    pub fn is_empty(&self) -> bool { self.index.is_empty() }

    /// O(1) 借用第 i 个曲段及其开部和两端的归属，越界返回 None。
    pub fn get(&self, i: usize) -> Option<WireSourceSpan<'_>> { self.index.get(i) }

    /// 当前线边上指定来源子区间的行号范围。任一编号越界返回 None。
    pub fn subinterval_range(&self, edge: usize, sub: usize) -> Option<core::ops::Range<usize>> {
        self.index.subinterval_range(edge, sub)
    }

    /// 规范线边按自身方向遍历的连续行号，边号无效时返回 None。
    pub fn edge_range(&self, edge: usize) -> Option<core::ops::Range<usize>> {
        self.index.edge_range(edge)
    }
}

use cosmos_region_boundary_checker::PublishedWireSourceOrder;
pub use cosmos_region_boundary_checker::{WireSourceVisit, WireVisitBoundary};

/// 原始来源方向上的材料经过。仅持有声明级目录，曲段和归属借自原分段表。
pub struct WireSourceOrder<'a> {
    trace: &'a WireSourcePartition<'a>,
    order: PublishedWireSourceOrder<'a>,
}

impl<'a> WireSourceOrder<'a> {
    pub fn partition(&self) -> &'a WireSourcePartition<'a> { self.trace }
    /// 按重走次数展开的逻辑行数，无需逐行分配。
    pub fn len(&self) -> usize { self.order.len() }
    pub fn is_empty(&self) -> bool { self.order.len() == 0 }
    /// O(1) 取得某个展平来源实际经过的连续行号范围，越界 None。
    pub fn source_range(&self,source:usize) -> Option<core::ops::Range<usize>> {
        self.order.source_range(source)
    }
    /// O(log(J+1)) 读取一次有向经过，J 为原子区间的来源声明数。越界 None。
    pub fn get(&self,i:usize) -> Option<WireSourceVisit<'_>> { self.order.get(i) }
}

use crate::{MeasureCost, WireLength, WireLengthScope};
use core::ops::Range;

impl WireSourceOrder<'_> {
    /// @brief 求指定半开经过行范围内选中部分的总长，重走按次数累计。
    /// @pre 行号属于当前有向经过目录，分量号属于原连通目录。允许跨轮廓，不补连接线。
    /// @post 返回自持非负纳米区间，宽度至多 2^-width_bits。孤立接点无长度。
    /// @complexity 每轮扫描 N 行，J 条声明的查找共 O(N log(J+1))，另计所选解析积分与位长。
    /// @thread_safety 同步只读，不保存外部引用。失败时无部分交付。
    pub fn measure_length(&self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(rows, scope, width_bits, CancellationToken::empty())
    }

    /// 可取消版。取消优先于范围和编号检查，交付前再次检查。
    pub fn measure_length_with_cancel(
        &self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<WireLength> {
        self.measure_length_with_cost(rows, scope, width_bits, cancel).map(|(length, _)| length)
    }

    /// 同时给出实际受控成本。edge_count 为范围行数，包含未选中的行。
    /// 完整轮读取整个范围，分母未分离时可提前结束一轮。
    pub fn measure_length_with_cost(
        &self, rows: Range<usize>, scope: WireLengthScope, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(WireLength, MeasureCost)> {
        let outer = size_of::<(
            [&Self; 4], [Result<(WireLength, MeasureCost)>; 4], [Result<WireLength>; 3],
            [Range<usize>; 4], [WireLengthScope; 4], [CancellationToken<'_>; 4], [u32; 4], u64,
        )>() + size_of::<Self>() - size_of::<PublishedWireSourceOrder<'_>>()
            + size_of::<WireSourcePartition<'_>>() - size_of::<PublishedWireSourcePartition<'_>>()
            + size_of::<RegionConnectivity<'_>>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.order.measure_length(rows, scope, width_bits, cancel, outer as u64)
    }
}

use crate::{WireSourceRun, WireLocationScope};

/// 单条原始轮廓上的最大连续部分，读取顺序从原轮廓的起点开始。
pub struct WireSourceRuns<'a> {
    order: &'a WireSourceOrder<'a>,
    runs: cosmos_region_boundary_checker::PublishedWireSourceRuns<'a>,
}

impl<'a> WireSourceRuns<'a> {
    /// @brief 从全局经过行号反查其起点、开部和终点分别属于哪个连续部分。
    /// @post 不在当前轮廓内返回 None。行有效而某处不入选时，只有对应位置为 None。
    /// @complexity R 个结果，时间 O(log(R+1))，常数空间。只读无分配。
    pub fn membership(&self, row: usize) -> Option<crate::WireRunMembership> {
        self.runs.membership(row)
    }

    /// @brief 量测当前目录中的第 index 个连续部分，跨缝时两个范围一起验收长度区间。
    /// @post 孤点精确为零，缺一点的整周计入全部正长行。越界报 ResultIndexOutOfRange。
    /// 成功结果自持，纳米区间的宽度至多 2^-width_bits。失败无部分交付。
    /// @complexity 每轮按该项的正长行数逐行二分读取，另计实际幅值与弧的解析积分。
    /// @thread_safety 同步只读借用，独占本次暂存。
    pub fn measure_length(&self, index: usize, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(index, width_bits, CancellationToken::empty())
    }

    /// 可取消版。取消优先于编号错误，移交前再次检查。
    pub fn measure_length_with_cancel(
        &self, index: usize, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<WireLength> {
        self.measure_length_with_cost(index, width_bits, cancel).map(|(length, _)| length)
    }

    /// 同时给出实际受控成本，edge_count 为该项的正长经过行数。
    pub fn measure_length_with_cost(
        &self, index: usize, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(WireLength, MeasureCost)> {
        let outer = size_of::<(
            [&Self; 4], [Result<(WireLength, MeasureCost)>; 4], [Result<WireLength>; 3],
            [usize; 4], [u32; 4], [CancellationToken<'_>; 4], u64,
        )>() + size_of::<Self>() - size_of::<cosmos_region_boundary_checker::PublishedWireSourceRuns<'_>>()
            + size_of::<WireSourceOrder<'_>>() - size_of::<PublishedWireSourceOrder<'_>>()
            + size_of::<WireSourcePartition<'_>>() - size_of::<PublishedWireSourcePartition<'_>>()
            + size_of::<RegionConnectivity<'_>>() - size_of::<PublishedRegionConnectivity<'_>>();
        self.runs.measure_length(index, width_bits, cancel, outer as u64)
    }

    pub fn order(&self) -> &'a WireSourceOrder<'a> { self.order }
    pub fn len(&self) -> usize { self.runs.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// @brief 读取第 i 个极大连通部分，越界返回 None。
    /// @post 跨缝先读尾部再读首部。后半只有接缝点时保留包含位，省略空范围。
    /// @complexity 正长部分 O(1)。孤点借用所在接点，代价同 junction_before。
    /// @thread_safety 无分配，原边切片只在本次借用期间有效。
    pub fn get(&self, i: usize) -> Option<WireSourceRun<'_>> {
        let [a, b] = self.runs.cells(i)?;
        let rows = self.runs.rows();
        let [first, tail] = self.runs.row_ranges(i)?;
        if first.is_empty() {
            let at = if first.start == rows.end {
                self.order.junction_after(first.start.checked_sub(1)?)?
            } else {
                self.order.junction_before(first.start)?
            };
            return Some(WireSourceRun::Point { at });
        }
        if self.runs.is_closed() && a == 0 && first.end == rows.end {
            return Some(WireSourceRun::Cycle { rows });
        }
        let second = (!tail.is_empty()).then_some(tail);
        Some(WireSourceRun::Span { first, second, start_included: a % 2 == 0, end_included: b % 2 == 0 })
    }
}

impl WireSourceOrder<'_> {
    /// @brief 在指定原轮廓的行进顺序中提取连续命中部分，保留孤点和端点开闭。
    /// @pre 编号属于线集与绑定的连通目录。不存在的轮廓或分量报 ResultIndexOutOfRange。
    /// @post 含原起点的部分优先，其余按首次遇到的次序。不同次重走按参数位置区分。
    /// @complexity C 条轮廓，J 条来源声明，本轮廓 N 行，R 个结果。
    /// O(log(C+1)+N log(J+1)) 时间，O(R) 输出，常数额外空间。
    /// @thread_safety 同步只读借用经过目录，失败不返回部分结果。
    pub fn runs(&self, contour: usize, scope: WireLocationScope) -> Result<WireSourceRuns<'_>> {
        self.runs_with_cancel(contour, scope, CancellationToken::empty())
    }

    /// 可取消版。进入、构造、核验和最后移交均检查取消。
    pub fn runs_with_cancel(
        &self, contour: usize, scope: WireLocationScope, cancel: CancellationToken<'_>,
    ) -> Result<WireSourceRuns<'_>> {
        let outer = size_of::<(
            [&Self; 4], [Result<WireSourceRuns<'_>>; 4], [WireLocationScope; 3],
            [usize; 3], [CancellationToken<'_>; 3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedWireSourceOrder<'_>>()
            + size_of::<WireSourcePartition<'_>>() - size_of::<PublishedWireSourcePartition<'_>>()
            + size_of::<RegionConnectivity<'_>>() - size_of::<PublishedRegionConnectivity<'_>>();
        let runs = self.order.runs(contour, scope, cancel, outer as u64)?;
        Ok(WireSourceRuns { order: self, runs })
    }
}

impl WireSourcePartition<'_> {
    /// @brief 按线集自身的展平来源顺序和真实片段方向展开分段结果。
    /// @post 反向经过同时反转行序、曲段、端点归属与共边左右。保留规范行号。
    /// @complexity J 条来源声明，O(J log(J+1)) 时间，O(J) 暂存和索引。
    /// @thread_safety 只读借用当前表，失败、取消均不返回部分结果。
    pub fn source_order(&self) -> Result<WireSourceOrder<'_>> {
        self.source_order_with_cancel(CancellationToken::empty())
    }

    /// 可取消版。原始线集与连通查询必须在分段表的整个借用期间有效。
    pub fn source_order_with_cancel(&self,cancel:CancellationToken<'_>) -> Result<WireSourceOrder<'_>> {
        let outer = size_of::<(
            [&Self;4], [Result<WireSourceOrder<'_>>;4], [Result<PublishedWireSourceOrder<'_>>;2],
            [CancellationToken<'_>;3], u64,
        )>() + size_of::<Self>() - size_of::<PublishedWireSourcePartition<'_>>()
            + size_of::<RegionConnectivity<'_>>() - size_of::<PublishedRegionConnectivity<'_>>();
        let order = self.index.source_order(cancel,outer as u64)?;
        Ok(WireSourceOrder { trace:self,order })
    }
}

impl RegionConnectivity<'_> {
    /// @brief 沿材料和有向来源切口共同分段，分别给出每行的全部经过和材料归属。
    /// @pre 线集与材料使用同一坐标系。两者都可以为空。
    /// @post 每行开部属于唯一原子区间。允许解析辅助切口，派生支撑按自身来源解释。
    /// @complexity 按实际子区间参与共同排列和分量归属，另按线边数与子区间数线性建表。
    /// @thread_safety 同步只读并借用目录和线集。失败时不返回部分结果。
    pub fn trace_wire<'a>(&'a self, wire: &'a WireSet) -> Result<WireSourcePartition<'a>> {
        self.trace_wire_with_cancel(wire, CancellationToken::empty())
    }

    /// 可取消版。计算中以及交付几何与三张目录之前检查取消。
    pub fn trace_wire_with_cancel<'a>(
        &'a self, wire: &'a WireSet, cancel: CancellationToken<'_>,
    ) -> Result<WireSourcePartition<'a>> {
        let outer = size_of::<(
            [&WireSet; 4], [&Self; 4], [CancellationToken<'_>; 3],
            [Result<WireSourcePartition<'_>>; 4], [Result<PublishedWireSourcePartition<'_>>; 2], u64,
        )>() + size_of::<Self>() - size_of::<PublishedRegionConnectivity<'_>>();
        let index = trace_wire_sources(&wire.0, self.published(), cancel, outer as u64)?;
        Ok(WireSourcePartition { wire, connectivity: self, index })
    }
}
