use super::{NearestArc, NearestMaterial, PointRegionDistance, PointRegionDistances, Record, RegionCoordinate, RegionPoint, read_arc};
use crate::{error::{capacity_error, observe_at, rejected, require}, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, shared_result_control_cost};
use core::mem::size_of;

/// 冻结最近查询与其私有行内索引共同持有，结果独立于几何源。只接受稳定查询序号及
/// 该查询内的点或弧序号。偏移只由同一冻结行实际解码生成，移动持有者不改变绑定。
/// 多见证行建表 O(Q+W) 次读取，Q 为查询数，W 为多见证行的见证数。单条读取 O(1)。
pub struct IndexedPointRegionDistances {
    value: PointRegionDistances,
    offsets: Option<SharedBuffer<u64>>,
}

impl IndexedPointRegionDistances {
    /// 消费已签发原序结果。按其真实冻结申请、外层工作集和索引新申请共同准入。
    pub fn new(value: PointRegionDistances, cancel: CancellationToken<'_>, outer: u64) -> Result<Self> {
        let local = size_of::<(
            [PointRegionDistances; 3], [Result<Self>; 3], [ResourceLedger; 2],
            [PointRegionDistance<'_>; 4], [NearestMaterial<'_>; 4], [Record<'_>; 6],
            [NearestArc<'_>; 4], [RegionPoint<'_>; 4], [RegionCoordinate<'_>; 8],
            [BudgetedBuffer<'_, u64, Building>; 3], [BudgetedBuffer<'_, u64, Frozen>; 3],
            [PreparedResult<'_, u64>; 3], [CancellationToken<'_>; 8], [usize; 32],
        )>() as u64;
        let shared = shared_result_control_cost::<u64>()?;
        let fixed = outer.checked_add(local).and_then(|n| n.checked_add(shared))
            .ok_or_else(capacity_error)?;
        let borrowed = value.words.allocation_bytes().checked_add(cancel.borrowed_state_bytes() as u64)
            .ok_or_else(capacity_error)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        let result = prepare(&value, &ledger, cancel).and_then(|prepared| {
            observe_at(cancel, ErrorStage::Commit)?;
            if let Some(prepared) = prepared { prepared.finish_for_return().map(Some).map_err(|(error, _)| error) }
            else { Ok(None) }
        });
        if !matches!(&result, Ok(Some(_))) { ledger.seal()?; }
        Ok(Self { value, offsets: result? })
    }

    pub fn allocation_bytes(&self) -> u64 {
        self.value.words.allocation_bytes() + self.offsets.as_ref().map_or(0, SharedBuffer::allocation_bytes)
    }

    pub fn get(&self, query: usize) -> Option<PointRegionDistance<'_>> { self.value.get(query) }

    pub fn query_count(&self) -> usize { self.value.len() }

    pub fn point(&self, query: usize, witness: usize) -> Result<RegionPoint<'_>> {
        let row = self.row(query)?;
        if witness >= row.point_count() { return Err(range()); }
        let offset = self.offset(query, witness)?;
        Record::new(row.points.get(offset..).ok_or_else(rejected)?).point()
    }

    pub fn arc(&self, query: usize, witness: usize) -> Result<NearestArc<'_>> {
        let row = self.row(query)?;
        if witness >= row.arc_count() { return Err(range()); }
        let index = row.point_count().checked_add(witness).ok_or_else(capacity_error)?;
        let offset = self.offset(query, index)?;
        read_arc(&mut Record::new(row.arcs.get(offset..).ok_or_else(rejected)?))
    }

    fn row(&self, query: usize) -> Result<NearestMaterial<'_>> {
        self.get(query).and_then(|row| row.nearest).ok_or_else(range)
    }

    fn offset(&self, query: usize, index: usize) -> Result<usize> {
        let Some(offsets) = &self.offsets else { return Ok(0); };
        let offsets = offsets.as_slice();
        let start = usize::try_from(*offsets.get(query).ok_or_else(rejected)?).map_err(|_| capacity_error())?;
        if start == 0 { return Ok(0); }
        let position = start.checked_add(index).ok_or_else(capacity_error)?;
        usize::try_from(*offsets.get(position).ok_or_else(rejected)?).map_err(|_| capacity_error())
    }
}

fn range() -> Error { Error::new(ErrorCode::ResultIndexOutOfRange) }

fn count(row: &NearestMaterial<'_>) -> Result<usize> {
    row.point_count().checked_add(row.arc_count()).ok_or_else(capacity_error)
}

fn prepare<'l>(
    value: &PointRegionDistances, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PreparedResult<'l, u64>>> {
    let extra = value.iter().try_fold(0usize, |total, row| {
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let Some(row) = row.nearest else { return Ok(total); };
        let n = count(&row)?;
        total.checked_add(if n > 1 { n } else { 0 }).ok_or_else(capacity_error)
    })?;
    if extra == 0 { return Ok(None); }
    let words = value.len().checked_add(extra).ok_or_else(capacity_error)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = buffer.loan();
        loan.fill_to(words, 0, cancel)?;
        build(value, loan.as_mut_slice(), cancel)?;
    }
    let frozen = buffer.freeze(words).map_err(|(error, _)| error)?;
    frozen.try_prepare_shared().map(Some).map_err(|(error, _)| error)
}

fn build(value: &PointRegionDistances, offsets: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    let mut position = value.len();
    for (query, row) in value.iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let Some(row) = row.nearest else { continue; };
        if count(&row)? <= 1 { continue; }
        offsets[query] = position as u64;
        let mut points = Record::new(row.points);
        for _ in 0..row.point_count() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            *offsets.get_mut(position).ok_or_else(rejected)? = (row.points.len() - points.len()) as u64;
            points.point()?;
            position += 1;
        }
        points.finish()?;
        let mut arcs = Record::new(row.arcs);
        for _ in 0..row.arc_count() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            *offsets.get_mut(position).ok_or_else(rejected)? = (row.arcs.len() - arcs.len()) as u64;
            read_arc(&mut arcs)?;
            position += 1;
        }
        arcs.finish()?;
    }
    require(position == offsets.len())
}
