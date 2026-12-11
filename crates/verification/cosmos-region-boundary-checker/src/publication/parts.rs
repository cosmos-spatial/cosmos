use super::{
    PreparedRegion, PublishedRegion, PublishedRegionComponent, PublishedRegionEdge, PublishedRegionWalk, RegionPoint,
    payload::Payload, shape::Shape,
};
use crate::{
    error::{capacity_error, observe, rejected, require},
    region_boolean::{WORKING_SET_LIMIT, frontier::{FacePatch, PreparedFace}},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Building, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::mem::{size_of, size_of_val};

const DIRECTORY_ROW: usize = 7;

/// 一批自持的已检分件。每件可借读完整规范区域；编号及真面号属于本批。
pub struct PublishedRegionParts {
    words: SharedBuffer<u32>,
    count: usize,
}

/// 当前分件的规范区域视图。编号只在该件内解释。
pub struct PublishedRegionPart<'a> {
    face: usize,
    payload: Payload<'a>,
}

impl<'a> PublishedRegionPart<'a> {
    /// 共同排列中的有界真面号。
    pub fn face(&self) -> usize { self.face }
    pub fn point_count(&self) -> usize { self.payload.shape.points }
    pub fn edge_count(&self) -> usize { self.payload.shape.edges }
    pub fn walk_count(&self) -> usize { self.payload.shape.walks }
    pub fn component_count(&self) -> usize { self.payload.shape.components }
    /// 提取入口已计入本件的目录行和实际规范载荷。
    pub fn extraction_bytes(&self) -> u64 {
        (size_of_val(self.payload.words) + size_of::<[u32; DIRECTORY_ROW]>()) as u64
    }
    pub fn point(&self, index: usize) -> Option<RegionPoint<'a>> { self.payload.point(index).ok() }
    pub fn edge(&self, index: usize) -> Option<PublishedRegionEdge<'a>> { self.payload.edge(index).ok() }
    pub fn walk(&self, index: usize) -> Option<PublishedRegionWalk<'a>> { self.payload.walk(index).ok() }
    pub fn component(&self, index: usize) -> Option<PublishedRegionComponent<'a>> { self.payload.component(index).ok() }
}

impl PublishedRegionParts {
    pub fn allocation_bytes(&self) -> u64 { self.words.allocation_bytes() }
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }

    pub fn part(&self, index: usize) -> Option<PublishedRegionPart<'_>> {
        part(self.words.as_slice(), self.count, index).ok()
    }

    /// @brief 精确复制指定件的已检规范载荷到一个独立 Region。
    /// @post 成功的 Region 能脱离分件批及源输入继续参加原有布尔。
    /// @complexity W 为该件实际冻结字数，O(W) 时间和输出空间。只借该件目录及载荷。
    pub fn extract(&self, index: usize, cancel: CancellationToken<'_>, outer_control: u64) -> Result<PublishedRegion> {
        observe(cancel)?;
        let part = self.part(index).ok_or_else(|| Error::new(ErrorCode::ResultIndexOutOfRange))?;
        let Payload { words, shape } = part.payload;
        let borrowed = part.extraction_bytes();
        let local = size_of::<([PublishedRegionPart<'_>; 2], [Result<PublishedRegion>; 3], [Shape; 3],
            [BudgetedBuffer<'_, u32, Building>; 2], [CancellationToken<'_>; 4], [u64; 10])>() as u64;
        let control = resource_entry_control_cost::<u32>()?
            .checked_add(shared_result_control_cost::<u32>()?)
            .and_then(|value| value.checked_add(local))
            .and_then(|value| value.checked_add(outer_control)).ok_or_else(capacity_error)?;
        let ledger = ResourceLedger::new(borrowed, control, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        let result = (|| {
            let mut owner = allocate(&ledger, words.len())?;
            append(&mut owner, words, cancel)?;
            require_equal(owner.as_slice(), words, cancel)?;
            let owner = owner.freeze(words.len()).map_err(|(error, _)| error)?;
            let words = owner.try_prepare_shared().map_err(|(error, _)| error)?;
            PreparedRegion { words, shape }.finish(cancel)
        })();
        if result.is_err() { ledger.seal()?; }
        result
    }
}

fn part(words: &[u32], count: usize, index: usize) -> Result<PublishedRegionPart<'_>> {
    require(index < count)?;
    let directory = count.checked_mul(DIRECTORY_ROW).ok_or_else(capacity_error)?;
    let start = index * DIRECTORY_ROW;
    let row = words.get(start..start+DIRECTORY_ROW).ok_or_else(rejected)?;
    let &[face, from, to, points, edges, walks, components] = row else { return Err(rejected()); };
    require(from as usize >= directory && from < to)?;
    let shape = Shape::from_counts(points as usize, edges as usize, walks as usize, components as usize)?;
    let words = words.get(from as usize..to as usize).ok_or_else(rejected)?;
    Ok(PublishedRegionPart { face: face as usize, payload: Payload { shape, words } })
}

pub(crate) struct PartsWriter<'l> {
    ledger: &'l ResourceLedger,
    buffer: BudgetedBuffer<'l, u32, Building>,
    capacity: usize,
    filled: usize,
}

impl<'l> PartsWriter<'l> {
    pub(crate) fn new(ledger: &'l ResourceLedger, count: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        let directory = count.checked_mul(DIRECTORY_ROW).ok_or_else(capacity_error)?;
        let mut buffer = allocate(ledger, directory)?;
        buffer.loan().fill_to(directory, 0, cancel)?;
        Ok(Self { ledger, buffer, capacity: count, filled: 0 })
    }

    /// 拷入实际检查过的当前一件后立即释放其临时 owner，批次只持有一个连续载荷。
    pub(crate) fn push<S>(
        &mut self, target: FacePatch<'_, S>, piece: PreparedFace<'l, '_, S>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        require(self.filled < self.capacity)?;
        let (face, piece) = piece.accept(target, self.filled, cancel)?;
        let start = self.buffer.len();
        let end = start.checked_add(piece.words.len()).ok_or_else(capacity_error)?;
        let shape = piece.shape;
        let mut row = [0u32; DIRECTORY_ROW];
        for (slot, value) in row.iter_mut().zip([face, start, end, shape.points, shape.edges, shape.walks, shape.components]) {
            *slot = u32::try_from(value).map_err(|_| capacity_error())?;
        }
        if end > self.buffer.capacity() {
            let capacity = end.max(self.buffer.capacity().saturating_mul(2)).min(u32::MAX as usize);
            // 倍增保持所有旧目录复制的总规模线性。扩容时两份物理区均计入准入。
            let mut next = allocate(self.ledger, capacity)?;
            append(&mut next, self.buffer.as_slice(), cancel)?;
            self.buffer = next;
        }
        append(&mut self.buffer, piece.words.as_slice(), cancel)?;
        let record = self.filled * DIRECTORY_ROW;
        self.buffer.loan().as_mut_slice()[record..record + DIRECTORY_ROW].copy_from_slice(&row);
        let readback = part(self.buffer.as_slice(), self.capacity, self.filled)?;
        let actual = readback.payload.shape;
        require(readback.face == face && [actual.points, actual.edges, actual.walks, actual.components]
            == [shape.points, shape.edges, shape.walks, shape.components])?;
        require_equal(readback.payload.words, piece.words.as_slice(), cancel)?;
        self.filled += 1;
        Ok(())
    }

    pub(crate) fn prepare(
        self, expected_faces: impl Iterator<Item = usize>, cancel: CancellationToken<'_>,
    ) -> Result<PreparedRegionParts<'l>> {
        require(self.capacity == self.filled)?;
        let len = self.buffer.len();
        let buffer = self.buffer.freeze(len).map_err(|(error, _)| error)?;
        let words = buffer.as_slice();
        let mut next = self.capacity * DIRECTORY_ROW;
        let mut seen = 0usize;
        for (index, face) in expected_faces.enumerate() {
            observe(cancel)?;
            let piece = part(words, self.capacity, index)?;
            require(piece.face == face && words[index * DIRECTORY_ROW + 1] as usize == next)?;
            piece.payload.verify_directory()?;
            next = next.checked_add(piece.payload.words.len()).ok_or_else(capacity_error)?;
            seen += 1;
        }
        require(seen == self.capacity && next == len)?;
        let words = buffer.try_prepare_shared().map_err(|(error, _)| error)?;
        Ok(PreparedRegionParts { words, count: self.capacity })
    }
}

pub(crate) struct PreparedRegionParts<'l> {
    words: PreparedResult<'l, u32>,
    count: usize,
}

impl PreparedRegionParts<'_> {
    pub(crate) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedRegionParts> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _)| error)?;
        Ok(PublishedRegionParts { words, count: self.count })
    }
}

pub(crate) fn parts_control_bytes() -> u64 {
    size_of::<(
        [BudgetedBuffer<'_, u32, Building>; 5], [PreparedRegion<'_>; 3],
        [PartsWriter<'_>; 3], [Result<PreparedRegionParts<'_>>; 4],
        [Result<PublishedRegionParts>; 3], [PublishedRegionPart<'_>; 3], [Shape; 4],
        [u32; DIRECTORY_ROW * 3], [usize; 20], [u64; 10], [Result<()>; 8],
        [CancellationToken<'_>; 6], [Result<BufferLayout<u32>>; 3],
    )>() as u64
}

fn allocate(ledger: &ResourceLedger, count: usize) -> Result<BudgetedBuffer<'_, u32, Building>> {
    let count = u32::try_from(count).map_err(|_| capacity_error())?;
    BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(u64::from(count))?)
}

fn append(
    target: &mut BudgetedBuffer<'_, u32, Building>, input: &[u32], cancel: CancellationToken<'_>,
) -> Result<()> {
    let start = target.len();
    let end = start.checked_add(input.len()).ok_or_else(capacity_error)?;
    let mut loan = target.loan();
    loan.fill_to(end, 0, cancel)?;
    for (dst, src) in loan.as_mut_slice()[start..end].chunks_mut(256).zip(input.chunks(256)) {
        observe(cancel)?;
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn require_equal(left: &[u32], right: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(left.len() == right.len())?;
    for (left, right) in left.chunks(256).zip(right.chunks(256)) {
        observe(cancel)?;
        require(left == right)?;
    }
    Ok(())
}
