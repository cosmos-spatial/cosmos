//! 读取真实源并保存单片的自持参数记录。几何选择和归并均由外部生产组件决定。
use super::{adapt, super::{AlgebraicDistanceSource as Source, Arena, Feature, Scalar, range::Range, storage}};
use super::super::super::buffer::Buffer;
use crate::error::{capacity_error, observe, rejected};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_region_boundary::line_projection;
use cosmos_runtime::BudgetedScratch;

#[derive(Clone,Copy)]
pub(super) struct Endpoint {
    start: usize,
    len: usize,
    bound: Option<Range>,
}

pub(super) type Span = [Endpoint; 2];

impl Endpoint {
    /// 只保存本端可达的节点。原活动区在下一片重用，句柄仅指向连续临时字表。
    pub(super) fn save(w: &Arena<'_, '_>, value: Scalar, pool: &mut Buffer<'_,u32>) -> Result<Self> {
        let packed = storage::prepare(w, value.0, w.ledger, w.cancel)?;
        let start = pool.len();
        let len = packed.len();
        pool.extend(packed.as_slice(), w.cancel)?;
        Ok(Self { start, len, bound: value.range(w) })
    }

    pub(super) fn words(self, pool: &[u32]) -> Result<&[u32]> {
        let end = self.start.checked_add(self.len).ok_or_else(capacity_error)?;
        pool.get(self.start..end).ok_or_else(rejected)
    }

    pub(super) fn compare(self, other: Self, pool: &[u32], w: &mut Arena<'_, '_>) -> Result<Ordering> {
        observe(w.cancel)?;
        if let Some(order) = self.bound.zip(other.bound).and_then(|(a,b)| a.compare(b)) { return Ok(order); }
        super::scalar::compare(w, self.words(pool)?, other.words(pool)?)
    }
}

pub(super) struct Table<'l> {
    pub(super) packed: Packed<'l>,
    pub(super) order: BudgetedScratch<'l,usize>,
}

/// 逐片投影与同线换帧共用逐端点的可达式压缩。原始字池只接受已核记录。
pub(super) struct Packed<'l> {
    pool: Buffer<'l,u32>,
    pub(super) spans: BudgetedScratch<'l,Span>,
}

impl<'l> Packed<'l> {
    pub(super) fn new(w: &Arena<'l,'_>, n: usize) -> Result<Self> {
        Ok(Self {pool:Buffer::new(w.ledger,64)?,spans:BudgetedScratch::try_allocate(w.ledger,n)?})
    }

    pub(super) fn push(&mut self, w: &Arena<'_, '_>, [a,b]: [Scalar;2]) -> Result<()> {
        self.spans.push([Endpoint::save(w,a,&mut self.pool)?,Endpoint::save(w,b,&mut self.pool)?])
    }

    /// 压缩时已按活动表达式核过拓扑与幅值。排序、覆盖与冻结只能借读这份检查依据。
    pub(super) fn words(&self) -> &[u32] { self.pool.as_slice() }

    pub(super) fn records(&self, &[a,b]: &Span) -> Result<[&[u32];2]> {
        Ok([a.words(self.words())?,b.words(self.words())?])
    }
}

/// @brief 逐片交付实际点和真边，保存片序记录，预留同账排序目录。
/// @post 每片的活动标量在回收前压缩，目录和字池仅供本次构造与独立核验。
/// @complexity N 个片和点合计 O(N) 次读取，另计单片计算、存储与精确算术。
/// @thread_safety 同步只读已发布源。调用方独占活动区，失败时丢弃全部临时记录。
pub(super) fn collect<'l>(
    w: &mut Arena<'l,'_>, source: Source<'_>, inputs: [RationalInputLimbs<'_>;4],
) -> Result<Table<'l>> {
    let n = source.count()?;
    let mut packed = Packed::new(w,n)?;
    let order = BudgetedScratch::try_allocate(w.ledger,n)?;
    let mark = w.mark();
    let frame = adapt::frame(w,inputs)?;
    let base = w.mark();
    for i in 0..n {
        observe(w.cancel)?;
        let pair = match source.read(i,w)? {
            Feature::Curve(edge) => line_projection::curve(w,frame,adapt::piece(edge),|ctx,p| edge.contains(ctx,p))?,
            Feature::Point(point) => line_projection::point(w,frame,point)?,
        };
        packed.push(w,pair)?;
        w.trim(base);
    }
    w.trim(mark);
    Ok(Table { packed,order })
}
