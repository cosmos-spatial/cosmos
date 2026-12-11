use super::{AlgebraicBoundaryPiece, AlgebraicBoundaryPieceView, general::Packed, inset, payload::{Payload, pack}, verify};
use crate::{PublishedRegion, error::{capacity_error, observe, rejected, require}};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, SharedBuffer, SharedControlLayout};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::{cmp::Ordering, mem::{size_of, size_of_val}};
mod storage;
mod offset_origin;
use offset_origin::OffsetOrigin;
use storage::Storage;

pub(super) const MAX_VERTICES: usize = 10_000_000;

/// 绑定原始凸点环、外扩半径或零半径内缩、取消信号及账目。
pub struct DiskOffsetAdmission<'a> {
    source: &'a [Point],
    offset_radius_nm: Option<u32>,
    cancel: CancellationToken<'a>,
    ledger: ResourceLedger,
}

/// Producer 可写候选。只有独立 Checker 可以将冻结内容发布为代数区域。
pub struct DiskOffsetCandidate<'l, 'a> {
    admission: &'l DiskOffsetAdmission<'a>,
    words: BudgetedBuffer<'l, u64, Building>,
}

/// 独立持有的已检代数区域。调用账目及原材料均可在其仍存活时销毁。
pub struct PublishedAlgebraicRegion {
    storage: Storage,
    radius: u32,
    offset_origin: Option<OffsetOrigin>,
}

impl PublishedAlgebraicRegion {
    pub fn empty() -> Self { Self { storage: Storage::Empty, radius: 0, offset_origin: None } }

    pub(super) fn empty_offset(radius: u32) -> Self {
        Self { storage: Storage::Empty, radius, offset_origin: Some(OffsetOrigin::Empty) }
    }

    pub(super) fn from_inset(words: SharedBuffer<u64>, radius: u32) -> Self {
        Self { storage: Storage::Inset(words), radius, offset_origin: None }
    }

    pub(super) fn from_general(words:SharedBuffer<u32>) -> Self {
        Self { storage:Storage::General(words), radius:0, offset_origin: None }
    }

    pub(super) fn from_general_offset(words: SharedBuffer<u32>, source: PublishedRegion, radius: u32) -> Self {
        Self { storage: Storage::General(words), radius, offset_origin: Some(OffsetOrigin::Region(source)) }
    }

    /// 此结果带可用于闭圆盘外扩量测的已检构造依据时，返回外扩半径。
    pub fn disk_offset_measurement_radius_nm(&self) -> Option<u32> {
        self.offset_origin.as_ref().map(|_| self.radius)
    }

    pub(super) fn general_offset_seed(&self) -> Option<&PublishedRegion> {
        if let Some(OffsetOrigin::Region(source)) = &self.offset_origin { Some(source) } else { None }
    }

    /// 从同一已核规范凸顶点借用半径零的边界并按旧域签发原料。活跃外扩载荷只计一份。
    pub(super) fn compact_offset_seed(&self, cancel: CancellationToken<'_>, outer: u64) -> Result<PublishedRegion> {
        observe(cancel)?;
        require(matches!(self.offset_origin, Some(OffsetOrigin::Compact)))?;
        let Storage::ConvexRing(words) = &self.storage else { return Err(rejected()); };
        let outer = outer.checked_add(size_of::<Self>() as u64).ok_or_else(capacity_error)?;
        let zero = Self { storage: Storage::ConvexRing(words.try_clone()?), radius: 0, offset_origin: None };
        zero.to_region(cancel, outer)?.ok_or_else(rejected)
    }

    pub fn piece_count(&self) -> usize {
        match &self.storage {
            Storage::Empty => 0,
            Storage::ConvexRing(words) => Payload { vertices: words.as_slice(), radius: self.radius }.piece_count(),
            Storage::Inset(words) => words.len() / 3,
            Storage::General(words) => Packed::read(words.as_slice()).map_or(0,Packed::len),
        }
    }

    pub fn piece(&self, index: usize) -> Option<AlgebraicBoundaryPiece> {
        match &self.storage {
            Storage::Empty => None,
            Storage::ConvexRing(words) => Payload { vertices: words.as_slice(), radius: self.radius }.piece(index),
            Storage::Inset(words) => inset::piece(words.as_slice(), self.radius, index),
            Storage::General(_) => (index<self.piece_count()).then_some(AlgebraicBoundaryPiece::Expanded),
        }
    }

    pub fn piece_view(&self,index:usize) -> Option<AlgebraicBoundaryPieceView<'_>> {
        match &self.storage {
            Storage::General(words) => Packed::read(words.as_slice()).and_then(|view| view.piece(index)).ok(),
            _ => self.piece(index).map(AlgebraicBoundaryPieceView::Compact),
        }
    }

    pub fn general_walk_count(&self) -> Option<usize> {
        self.general().and_then(|shape| shape.ok().map(|view| view.walks))
    }

    pub fn piece_topology(&self,index:usize) -> Option<(usize,usize)> {
        if let Some(packed) = self.general() {
            return packed.and_then(|p|p.topology(index)).ok();
        }
        let count=self.piece_count();
        (index<count).then(||(0,(index+1)%count))
    }

    pub(super) fn general(&self) -> Option<Result<Packed<'_>>> {
        if let Storage::General(words) = &self.storage { Some(Packed::read(words.as_slice())) } else { None }
    }

    /// 计算边界与空集可直接判位。紧凑凸点环由调用者使用原凸源距离核。
    pub fn locate_published(&self, p: Point, cancel: CancellationToken<'_>) -> Result<Option<Ordering>> {
        self.locate_published_with_outer_control(p, cancel, 0)
    }

    /// 一般边界的定位暂存按同一账目计入外层仍活的工作集。紧凑分支不申请暂存。
    pub fn locate_published_with_outer_control(
        &self, p: Point, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<Option<Ordering>> {
        match &self.storage {
            Storage::Empty => { observe(cancel)?; Ok(Some(Ordering::Less)) },
            Storage::ConvexRing(_) => Ok(None),
            Storage::Inset(words) => inset::locate(words.as_slice(), self.radius, p, cancel).map(Some),
            Storage::General(words) => super::general::locate(
                Packed::read(words.as_slice())?,p,self.borrowed_bytes()?,cancel,outer,
            ).map(Some),
        }
    }

    /// 首个已发布能力域的精确距离核借用其规范特征点。
    pub fn disk_offset_vertex(&self, index: usize) -> Option<[i32; 2]> {
        let Storage::ConvexRing(words) = &self.storage else { return None; };
        Payload { vertices: words.as_slice(), radius: self.radius }.vertex(index)
    }
    pub fn disk_offset_vertex_count(&self) -> usize {
        match &self.storage { Storage::ConvexRing(words) => words.len(), _ => 0 }
    }
    pub fn disk_offset_radius(&self) -> u32 { self.radius }

    /// 同步网格导出和精确下游共用的冻结载荷、控制与保留原料计量。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        let boundary = self.boundary_borrowed_bytes()?;
        let Some(source) = self.general_offset_seed() else { return Ok(boundary); };
        // 发布对象已内联持有原料转接句柄。这里只额外登记共享控制和原几何页。
        let source_allocation = source.borrowed_bytes()?.checked_sub(size_of::<PublishedRegion>() as u64)
            .ok_or_else(capacity_error)?;
        boundary.checked_add(source_allocation).ok_or_else(capacity_error)
    }

    /// 量测入口同时登记完整解析载荷及外扩保留的原料页。内联句柄由发布对象覆盖。
    /// 供同步消费者按物理申请身份计量边界及其可选外扩原料。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 4]> {
        let [a, b] = match &self.storage {
            Storage::Empty => [[0; 2]; 2],
            Storage::ConvexRing(words) | Storage::Inset(words) => words.borrowed_allocation_ranges()?,
            Storage::General(words) => words.borrowed_allocation_ranges()?,
        };
        let [c, d] = match self.general_offset_seed() {
            Some(seed) => seed.borrowed_allocation_ranges()?,
            None => [[0; 2]; 2],
        };
        Ok([a, b, c, d])
    }

    pub(super) fn boundary_borrowed_bytes(&self) -> Result<u64> {
        let shared = match &self.storage {
            Storage::Empty => 0,
            Storage::ConvexRing(words) | Storage::Inset(words) => words.allocation_bytes(),
            Storage::General(words) => words.allocation_bytes(),
        };
        shared.checked_add(size_of::<Self>() as u64).ok_or_else(capacity_error)
    }
}

impl<'a> DiskOffsetAdmission<'a> {
    pub fn new(
        source: &'a [Point], radius: u32, cancel: CancellationToken<'a>, outer_control: u64,
    ) -> Result<Self> {
        Self::with_limit(source, Some(radius), cancel, outer_control, WORKING_SET_LIMIT)
    }

    /// 准入零半径内缩，保留凸源边界及紧凑存储合同。
    pub fn zero_inset(source: &'a [Point], cancel: CancellationToken<'a>, outer_control: u64) -> Result<Self> {
        Self::with_limit(source, None, cancel, outer_control, WORKING_SET_LIMIT)
    }

    fn with_limit(
        source: &'a [Point], offset_radius_nm: Option<u32>, cancel: CancellationToken<'a>, outer_control: u64, limit: u64,
    ) -> Result<Self> {
        observe(cancel)?;
        if source.len() < 3 || source.len() > MAX_VERTICES {
            let code = if source.len() < 3 { ErrorCode::ContractMismatch } else { ErrorCode::InputSizeExceeded };
            return Err(Error { code, stage: Some(ErrorStage::InputValidation), input_index: None });
        }
        let borrowed = (size_of_val(source) as u64).checked_add(size_of::<CancellationState>() as u64)
            .ok_or_else(capacity_error)?;
        let fixed = fixed_control()?.checked_add(outer_control).ok_or_else(capacity_error)?;
        let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
        Ok(Self { source, offset_radius_nm, cancel, ledger })
    }

    /// 按已合并凸角数申请唯一载荷。共享控制也在申请载荷前预检。
    pub fn candidate(&self, vertices: usize) -> Result<DiskOffsetCandidate<'_, 'a>> {
        observe(self.cancel)?;
        require((3..=self.source.len()).contains(&vertices))?;
        let layout = BufferLayout::for_capacity(vertices as u64)?;
        let shared = SharedControlLayout::<u64>::for_type()?.allocation_bytes();
        let cost = layout.allocation_bytes().checked_add(shared).ok_or_else(capacity_error)?;
        let current = self.ledger.snapshot();
        let total = current.borrowed.checked_add(current.used).and_then(|n| n.checked_add(current.pending))
            .and_then(|n| n.checked_add(cost)).ok_or_else(capacity_error)?;
        if total > current.reserved { return Err(Error::new(ErrorCode::BudgetExceeded)); }
        let words = BudgetedBuffer::try_allocate(&self.ledger, layout)?;
        Ok(DiskOffsetCandidate { admission: self, words })
    }

    /// 失败候选已全部销毁后，结束本调用并核对未遗留活动责任。
    pub fn seal_failure(&self) -> Result<()> { self.ledger.seal() }
}

impl DiskOffsetCandidate<'_, '_> {
    pub fn append(&mut self, point: Point) -> Result<()> {
        self.words.loan().append(pack(point))
    }

    /// @brief 独立检查原点环、冻结载荷及可读边界后移交相同所有者。
    /// @complexity 原点数 N、规范角数 M。时间 O(N+M)，只用固定检查暂存。
    /// @thread_safety 账目及构建载荷独占。取得共享控制后观察最终取消。
    pub fn verify_and_publish(self) -> Result<PublishedAlgebraicRegion> {
        let Self { admission, words } = self;
        observe(admission.cancel)?;
        let count = words.capacity();
        let frozen = words.freeze(count).map_err(|(error, _)| error)?;
        let radius = admission.offset_radius_nm.unwrap_or(0);
        let payload = Payload { vertices: frozen.as_slice(), radius };
        verify::verify(payload, admission.source, admission.cancel)?;
        observe(admission.cancel)?;
        let prepared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
        observe(admission.cancel)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        let offset_origin = admission.offset_radius_nm.map(|_| OffsetOrigin::Compact);
        Ok(PublishedAlgebraicRegion { storage: Storage::ConvexRing(words), radius, offset_origin })
    }
}

fn fixed_control() -> Result<u64> {
    let local = size_of::<(
        [DiskOffsetAdmission<'_>; 2], Result<DiskOffsetAdmission<'_>>,
        DiskOffsetCandidate<'_, '_>, Result<DiskOffsetCandidate<'_, '_>>,
        Result<BudgetedBuffer<'_, u64, Building>>, Result<BudgetedBuffer<'_, u64, Frozen>>,
        [Payload<'_>; 4], [Option<AlgebraicBoundaryPiece>; 4], [AlgebraicBoundaryPiece; 8],
        [Point; 12], [[i64; 2]; 12], [i128; 16], [usize; 20], [u64; 12],
        [CancellationToken<'_>; 8], [Result<()>; 8], [Result<PublishedAlgebraicRegion>; 3],
    )>() as u64;
    let entry = resource_entry_control_cost::<u64>()?;
    let publication = shared_result_control_cost::<u64>()?;
    local.checked_add(entry).and_then(|n| n.checked_add(publication))
        .ok_or_else(capacity_error)
}

#[cfg(test)]
#[path = "publication_tests.rs"]
mod tests;
