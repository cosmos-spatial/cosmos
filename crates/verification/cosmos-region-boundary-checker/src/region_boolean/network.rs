use super::{Execution, LineArc, PublishedRegion, WORKING_SET_LIMIT, frontier::{self, Frontier}, invariant, is_clean_entry};
use crate::{
    error::{capacity_error, observe, rejected, require},
    publication::{PublishedRegionParts, PreparedRegionParts},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ArcDirection, QuadraticInputLimbs, RationalInputLimbs, SourceDirection};
use cosmos_memory::SharedBuffer;
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};
use cosmos_support_checker::{PublishedSupport, SupportCarrier};
use core::mem::size_of;

mod input;
mod topology;
#[cfg(test)]
mod tests;

/// 原规范支撑及已核真面、半边环序的自持线网。计算极值只用于内部真面核验。
pub struct PublishedWireNetwork {
    support: PublishedSupport,
    topology: SharedBuffer<u32>,
    faces: usize,
}

/// 规范边的一侧。半边 2e 为规范正向，2e+1 为反向，面 0 是无界面。
pub struct WireNetworkHalfEdge {
    pub edge: usize,
    pub endpoints: [usize; 2],
    pub twin: usize,
    pub left_next: usize,
    pub left_face: usize,
    pub right_face: usize,
    pub direction: SourceDirection,
}

impl PublishedWireNetwork {
    pub fn support(&self) -> &PublishedSupport { &self.support }
    pub fn face_count(&self) -> usize { self.faces }
    pub fn bounded_face_count(&self) -> usize { self.faces - 1 }
    pub fn half_edge_count(&self) -> usize { 2 * self.support.edge_count() }

    /// 实际支撑与拓扑的载荷和控制区间，可与原支撑句柄合并计量。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 4]> {
        let [a, b] = self.support.borrowed_allocation_ranges()?;
        let [c, d] = self.topology.borrowed_allocation_ranges()?;
        Ok([a, b, c, d])
    }

    /// 起点、终点、双生、左后继及两侧真面均使用本线网编号。
    pub fn half_edge(&self, half: usize) -> Option<WireNetworkHalfEdge> {
        if half >= self.half_edge_count() { return None; }
        let edge = half / 2;
        let mut endpoints = self.support.edge(edge)?.endpoints;
        let direction = if half % 2 == 0 { SourceDirection::Forward }
        else { endpoints.swap(0, 1); SourceDirection::Reverse };
        let words = self.topology.as_slice();
        Some(WireNetworkHalfEdge {
            edge, endpoints, twin: half ^ 1, left_next: *words.get(2 * half)? as usize,
            left_face: *words.get(2 * half + 1)? as usize, right_face: *words.get(2 * (half ^ 1) + 1)? as usize,
            direction,
        })
    }

    /// 逆时针遍历规范点的出边环。越界返回 None。
    pub fn outgoing(&self, point: usize) -> Option<impl ExactSizeIterator<Item = usize> + '_> {
        if point >= self.support.point_count() { return None; }
        let start = 2 * self.half_edge_count() + point;
        let words = self.topology.as_slice();
        let (from, to) = (*words.get(start)? as usize, *words.get(start + 1)? as usize);
        Some(words.get(from..to)?.iter().map(|&half| half as usize))
    }

    /// @brief 由当前线网的一个有界真面取得独立规范 Region。
    /// @return 先观察取消。面 0 返回 ContractMismatch，越界返回 ResultIndexOutOfRange。
    /// @post 孔保留，桥不进入边界。结果独立于线网及其他面。
    /// @complexity O(1) 读取冻结分界目录并计入线网借用。局部建检仅消费本面实际分界，
    /// 其时间和动态空间随本面边数、局部候选和精确数值位长增长。
    /// @thread_safety 只借用不可变网络，暂存归还后最后观察取消再移交。
    pub fn face_region(&self, face: usize, cancel: CancellationToken<'_>, outer_control: u64) -> Result<PublishedRegion> {
        self.check_face_id(face, cancel)?;
        let ledger = ResourceLedger::new(self.borrowed_bytes()?, operation_control(outer_control)?,
            WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        self.run_face(face, &ledger, cancel, || {})
    }

    fn check_face_id(&self, face: usize, cancel: CancellationToken<'_>) -> Result<()> {
        observe(cancel)?;
        if face == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        if face >= self.faces { return Err(Error::new(ErrorCode::ResultIndexOutOfRange)); }
        Ok(())
    }

    fn face_boundary(&self, face: usize, cancel: CancellationToken<'_>) -> Result<&[u32]> {
        self.check_face_id(face, cancel)?;
        // 目录紧随半边表、规范顶点的出边偏移以及全部出半边。
        let table = 3 * self.half_edge_count() + self.support.point_count() + 1;
        topology::face_boundary(self.topology.as_slice(), table, face)
    }

    fn run_face(
        &self, face: usize, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
    ) -> Result<PublishedRegion> {
        let entry = observe(cancel);
        if !is_clean_entry(ledger) { entry?; return Err(invariant()); }
        let execution = Execution { ledger, cancel, domain: LineArc };
        let result = entry.and_then(|()| {
            let halves = self.face_boundary(face, cancel)?;
            for &half in halves {
                observe(cancel)?;
                let [left, right] = self.faces(half as usize)?;
                require(left == face && right != face)?;
            }
            execution.prepare_local(self, halves)
        }).and_then(|prepared| {
            before_commit();
            prepared.finish(cancel)
        });
        if result.is_err() { ledger.seal()?; }
        result
    }

    /// 枚举所有有界真面的闭包。嵌套闭环同时交付环带和内盘。
    pub fn polygonize(&self, cancel: CancellationToken<'_>, outer_control: u64) -> Result<PublishedRegionParts> {
        self.publish(cancel, outer_control, |execution| {
            execution.prepare_parts(self, |face| Ok(face != 0))?.finish(cancel)
        })
    }

    /// 合并所有有界真面。跨两个有界面的内缝不会出现在合并结果。
    pub fn merge_bounded_faces(&self, cancel: CancellationToken<'_>, outer_control: u64) -> Result<PublishedRegion> {
        self.publish(cancel, outer_control, |execution| {
            let mut frontier = BudgetedScratch::try_allocate(execution.ledger, self.half_edge_count())?;
            for half in 0..self.half_edge_count() {
                observe(cancel)?;
                let [left, right] = self.faces(half)?;
                if left != 0 && right == 0 { frontier.push(u32::try_from(half).map_err(|_| capacity_error())?)?; }
            }
            // 由原拓扑按无向边另扫真实外部侧，逐项核实际即将规范化的有向分界。
            let mut selected = frontier.as_slice().iter().copied();
            for edge in 0..self.support.edge_count() {
                observe(cancel)?;
                let [left, right] = self.faces(2 * edge)?;
                if (left == 0) != (right == 0) {
                    require(selected.next().map(|half| half as usize) == Some(2 * edge + usize::from(left == 0)))?;
                }
            }
            require(selected.next().is_none())?;
            let prepared = execution.prepare_local(self, frontier.as_slice())?;
            drop(frontier);
            prepared.finish(cancel)
        })
    }

    fn publish<T>(
        &self, cancel: CancellationToken<'_>, outer: u64,
        run: impl FnOnce(&Execution<'_, '_>) -> Result<T>,
    ) -> Result<T> {
        observe(cancel)?;
        let borrowed = self.borrowed_bytes()?;
        let fixed = operation_control(outer)?;
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        let execution = Execution { ledger: &ledger, cancel, domain: LineArc };
        let result = run(&execution);
        if result.is_err() { ledger.seal()?; }
        result
    }

    fn borrowed_bytes(&self) -> Result<u64> {
        let header = (size_of::<Self>() - size_of::<PublishedSupport>()) as u64;
        self.support.borrowed_bytes()?.checked_add(self.topology.allocation_bytes())
            .and_then(|sum| sum.checked_add(header)).ok_or_else(capacity_error)
    }
}

/// @brief 借已发布一维支撑建立完整真面及环序，增持原规范点、边和真实来源。
/// @pre 输入可为空，可有悬线、重走、相切和解析圆弧。
/// @post 整批自持。公开点和边编号与原支撑相同，内部极值细分只用于核真实面。
/// @complexity N 规范边、K 闭盒候选对，沿原通用线弧排列和独立检查；冻结额外 O(P+N)。
/// @thread_safety 一份工作集。没有临时活存储时观察最终取消并移交。
pub fn build_published_wire_network(
    support: &PublishedSupport, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWireNetwork> {
    observe(cancel)?;
    let fixed = [common_control(), input::control_bytes(), topology::control_bytes(), outer].into_iter()
        .try_fold(super::control::dimension_control_bytes()?, |sum, term| sum.checked_add(term).ok_or_else(capacity_error))?;
    let ledger = ResourceLedger::new(support.borrowed_bytes()?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    if !is_clean_entry(&ledger) { return Err(invariant()); }
    let execution = Execution { ledger: &ledger, cancel, domain: LineArc };
    let result = execution.with_wire_faces(support, |faces| topology::prepare(&execution, support, faces))
        .and_then(|(prepared, faces)| {
            let support = support.try_retain()?;
            observe(cancel)?;
            let topology = prepared.finish_for_return().map_err(|(error, _)| error)?;
            Ok(PublishedWireNetwork { support, topology, faces })
        });
    if result.is_err() { ledger.seal()?; }
    result
}

fn common_control() -> u64 {
    size_of::<(
        [Execution<'_, '_>; 4], [Result<PublishedWireNetwork>; 3], [WireNetworkHalfEdge; 4],
        [&PublishedSupport; 4], [Result<PublishedRegionParts>; 3], [Result<PublishedRegion>; 3],
        [Result<(PreparedResult<'_, u32>, usize)>; 3], [u64; 12], [usize; 22],
        [Result<PreparedRegionParts<'_>>; 3], [Result<&[u32]>; 4], [Result<super::PreparedRegion<'_>>; 4],
        [CancellationToken<'_>; 8], [Result<()>; 5],
    )>() as u64
}

fn operation_control(outer: u64) -> Result<u64> {
    frontier::control_bytes()?.checked_add(common_control()).and_then(|sum| sum.checked_add(outer)).ok_or_else(capacity_error)
}

impl Frontier for PublishedWireNetwork {
    fn face_count(&self) -> usize { self.faces }
    fn half_count(&self) -> usize { self.half_edge_count() }

    fn faces(&self, half: usize) -> Result<[usize; 2]> {
        let row = self.half_edge(half).ok_or_else(rejected)?;
        Ok([row.left_face, row.right_face])
    }

    fn endpoints(&self, half: usize) -> Result<[usize; 2]> {
        Ok(self.half_edge(half).ok_or_else(rejected)?.endpoints)
    }

    fn point(&self, point: usize) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        Ok(self.support.point(point).ok_or_else(rejected)?.0.map(Into::into))
    }

    fn carrier(&self, half: usize) -> Result<([RationalInputLimbs<'_>; 3], Option<ArcDirection>)> {
        let geometry = self.support.edge(half / 2).ok_or_else(rejected)?.carrier;
        let (terms, direction) = match geometry {
            SupportCarrier::Line { a, b, c } => ([a, b, c], None),
            SupportCarrier::Circle { h, k, radius_squared } => {
                let direction = if half % 2 == 0 { ArcDirection::Counterclockwise }
                else { ArcDirection::Clockwise };
                ([h, k, radius_squared], Some(direction))
            }
        };
        Ok((terms.map(Into::into), direction))
    }
}
