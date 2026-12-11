use super::{Execution, PreparedRegion, prepare_accounted_strict_contours};
use crate::{
    error::{capacity_error, observe, rejected, require},
    publication::{PartsWriter, PreparedRegionParts, parts_control_bytes},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, ContourClosure, ContourInput, QuadraticInputLimbs, RationalInputLimbs};
use cosmos_runtime::BudgetedScratch;
use cosmos_support_checker::{ProjectionEdge, PublishedGeometryProjection, with_projected_fragments};
use core::{mem::size_of, slice};

mod arrangement;
mod binding;
#[cfg(test)]
pub(super) mod tests;
pub(super) use arrangement::ArrangementFrontier;
pub(crate) use binding::{FacePatch, PreparedFace};
use binding::CheckedFrontier;

/// 实际已核面和半边的只读来源。编号取自同一不可变嵌入。
pub(super) trait Frontier {
    fn face_count(&self) -> usize;
    fn half_count(&self) -> usize;
    fn faces(&self, half: usize) -> Result<[usize; 2]>;
    fn endpoints(&self, half: usize) -> Result<[usize; 2]>;
    fn point(&self, vertex: usize) -> Result<[QuadraticInputLimbs<'_>; 2]>;
    fn carrier(&self, half: usize) -> Result<([RationalInputLimbs<'_>; 3], Option<ArcDirection>)>;
}

pub(super) fn control_bytes() -> Result<u64> {
    let local = size_of::<(
        [BudgetedScratch<'_, usize>; 8], [BudgetedScratch<'_, ContourInput<'_, '_, '_>>; 3],
        [Result<PreparedRegion<'_>>; 3], [Result<PreparedRegionParts<'_>>; 2],
        [ProjectionEdge<'_>; 4], [Result<[QuadraticInputLimbs<'_>; 2]>; 3], [usize; 38],
        [&[usize]; 10], [&[u32]; 8], [CancellationToken<'_>; 9], [u64; 14], [Result<()>; 8],
    )>() as u64 + binding::control_bytes();
    super::geometry_control_bytes()?.checked_add(parts_control_bytes())
        .and_then(|sum| sum.checked_add(local)).ok_or_else(capacity_error)
}

impl<'l> Execution<'l, '_> {
    /// @brief 一次扫描全球半边，按已核左侧真面建立稳定分件目录。
    /// @post 每个选定真面有一件，实际左右异面才有分界。内部共享缝保留一对反向半边。
    /// @complexity F 真面数、H 半边数，目录及覆盖核验 O(F+H) 时间和存储。
    /// 每件单独规范化它的边界。所有局部输入累计至多 H，不按件重扫原共同排列。
    pub(super) fn prepare_parts<S: Frontier>(
        &self, source: &S, selected: impl Fn(usize) -> Result<bool>,
    ) -> Result<PreparedRegionParts<'l>> {
        self.with_checked_frontier(source, selected, |checked| {
            let cancel = self.cancel;
            let mut writer = PartsWriter::new(self.ledger, checked.faces().len(), cancel)?;
            for slot in 0..checked.faces().len() {
                observe(cancel)?;
                let piece = self.prepare_face(checked.patch(slot)?)?;
                writer.push(checked.patch(slot)?, piece, cancel)?;
            }
            writer.prepare(checked.faces().iter().copied(), cancel)
        })
    }

    fn with_checked_frontier<S: Frontier, T>(
        &self, source: &S, selected: impl Fn(usize) -> Result<bool>,
        consume: impl FnOnce(CheckedFrontier<'_, S>) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let mut face_ids = BudgetedScratch::try_allocate(self.ledger, source.face_count())?;
        for face in 0..source.face_count() {
            observe(cancel)?;
            if selected(face)? { face_ids.push(face)?; }
        }
        let mut starts = self.slots::<usize>(source.face_count().checked_add(1).ok_or_else(capacity_error)?)?;
        for half in 0..source.half_count() {
            observe(cancel)?;
            let [left, right] = source.faces(half)?;
            require(left < source.face_count() && right < source.face_count())?;
            if left != right && selected(left)? {
                starts.as_mut_slice()[left + 1] += 1;
            }
        }
        let starts = starts.as_mut_slice();
        for face in 1..starts.len() {
            observe(cancel)?;
            starts[face] = starts[face].checked_add(starts[face - 1]).ok_or_else(capacity_error)?;
        }
        let mut directory = self.slots::<u32>(*starts.last().ok_or_else(rejected)?)?;
        let mut cursor = self.slots::<usize>(source.face_count())?;
        for (next, &start) in cursor.as_mut_slice().iter_mut().zip(starts.iter()) {
            observe(cancel)?;
            *next = start;
        }
        for half in 0..source.half_count() {
            observe(cancel)?;
            let [left, right] = source.faces(half)?;
            if left != right && selected(left)? {
                let index = &mut cursor.as_mut_slice()[left];
                *directory.as_mut_slice().get_mut(*index).ok_or_else(rejected)? =
                    u32::try_from(half).map_err(|_| capacity_error())?;
                *index += 1;
            }
        }
        drop(cursor);
        let checked = CheckedFrontier::verify(self, source, &selected, starts, directory.as_slice(), face_ids.as_slice())?;
        consume(checked)
    }

    fn verify_frontier(
        &self, source: &impl Frontier, selected: &impl Fn(usize) -> Result<bool>,
        starts: &[usize], directory: &[u32], actual_faces: &[usize],
    ) -> Result<()> {
        let mut seen = self.slots::<bool>(source.half_count())?;
        let mut faces = actual_faces.iter().copied();
        for face in 0..source.face_count() {
            observe(self.cancel)?;
            let retain = selected(face)?;
            let entries = directory.get(starts[face]..starts[face + 1]).ok_or_else(rejected)?;
            if retain { require(faces.next() == Some(face) && !entries.is_empty())?; }
            else { require(entries.is_empty())?; }
            for &half in entries {
                observe(self.cancel)?;
                let half = half as usize;
                let [left, right] = source.faces(half)?;
                let entry = seen.as_mut_slice().get_mut(half).ok_or_else(rejected)?;
                require(left == face && left != right && !*entry)?;
                *entry = true;
            }
        }
        require(faces.next().is_none())?;
        for (edge, pair) in seen.as_slice().chunks_exact(2).enumerate() {
            observe(self.cancel)?;
            let [left, right] = source.faces(edge * 2)?;
            require(source.faces(edge * 2 + 1)? == [right, left])?;
            require(pair[0] == (left != right && selected(left)?)
                && pair[1] == (left != right && selected(right)?))?;
        }
        require(source.half_count() % 2 == 0)
    }

    /// @brief 仅用目标分界作一次严格局部造面及冻结。不读取其他面的支撑。
    pub(super) fn prepare_local(&self, source: &impl Frontier, halves: &[u32]) -> Result<PreparedRegion<'l>> {
        let cancel = self.cancel;
        let points = halves.len().checked_mul(2).ok_or_else(capacity_error)?;
        let input = Local { source, halves, points };
        with_projected_fragments(&[input], self.ledger, cancel, |fragments, bits| {
            let mut contours = BudgetedScratch::try_allocate(self.ledger, fragments.len())?;
            for fragment in fragments {
                observe(cancel)?;
                // 已明确每条边的左面；严格核验从实际有向片段恢复闭合游走。
                contours.push(ContourInput { fragments: slice::from_ref(fragment), closure: ContourClosure::Open })?;
            }
            prepare_accounted_strict_contours(contours.as_slice(), fragments.len(), bits, self.ledger, cancel)
        })
    }
}

struct Local<'a, S> {
    source: &'a S,
    halves: &'a [u32],
    points: usize,
}

impl<S: Frontier> PublishedGeometryProjection for Local<'_, S> {
    fn point_count(&self) -> usize { self.points }
    fn edge_count(&self) -> usize { self.halves.len() }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        observe(cancel)?;
        let half = *self.halves.get(index / 2).ok_or_else(rejected)? as usize;
        self.source.point(self.source.endpoints(half)?[index % 2])
    }

    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, mut visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        for (index, &half) in self.halves.iter().enumerate() {
            observe(cancel)?;
            let (coefficients, direction) = self.source.carrier(half as usize)?;
            visit(ProjectionEdge { coefficients, endpoints: [2 * index, 2 * index + 1], direction })?;
        }
        Ok(())
    }
}
