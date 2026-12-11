use super::{Execution, Frontier, PreparedRegion, observe, rejected, require, size_of};
use cosmos_foundation::{CancellationToken, Result};
use core::ptr;

/// 保留已核的完整目录及其实际几何。回调只能从同一目录借出分件位置。
pub(super) struct CheckedFrontier<'a, S> {
    source: &'a S,
    starts: &'a [usize],
    directory: &'a [u32],
    faces: &'a [usize],
}

impl<'a, S: Frontier> CheckedFrontier<'a, S> {
    pub(super) fn verify(
        execution: &Execution<'_, '_>, source: &'a S, selected: &impl Fn(usize) -> Result<bool>,
        starts: &'a [usize], directory: &'a [u32], faces: &'a [usize],
    ) -> Result<Self> {
        execution.verify_frontier(source, selected, starts, directory, faces)?;
        Ok(Self { source, starts, directory, faces })
    }

    pub(super) fn faces(&self) -> &'a [usize] { self.faces }

    pub(super) fn patch(&self, slot: usize) -> Result<FacePatch<'a, S>> {
        let face = *self.faces.get(slot).ok_or_else(rejected)?;
        let halves = slice_for_face(self.starts, self.directory, face)?;
        Ok(FacePatch { source: self.source, starts: self.starts, directory: self.directory, faces: self.faces, slot, face, halves })
    }
}

/// 实际面号、槽和精确分界范围必须来自同一已核目录。
pub(crate) struct FacePatch<'a, S> {
    source: &'a S,
    starts: &'a [usize],
    directory: &'a [u32],
    faces: &'a [usize],
    slot: usize,
    face: usize,
    halves: &'a [u32],
}

/// 局部严格冻结结果携带生成它的实际几何及目录位置，不能再被标记为另一面。
pub(crate) struct PreparedFace<'l, 'a, S> {
    origin: FacePatch<'a, S>,
    region: PreparedRegion<'l>,
}

impl<'l, S> PreparedFace<'l, '_, S> {
    pub(crate) fn accept(self, target: FacePatch<'_, S>, slot: usize, cancel: CancellationToken<'_>) -> Result<(usize, PreparedRegion<'l>)> {
        observe(cancel)?;
        let origin = &self.origin;
        require(slot == target.slot && origin.slot == slot && origin.face == target.face
            && ptr::eq(origin.source, target.source)
            && ptr::eq(origin.starts, target.starts) && ptr::eq(origin.directory, target.directory)
            && ptr::eq(origin.faces, target.faces) && ptr::eq(origin.halves, target.halves))?;
        Ok((origin.face, self.region))
    }
}

impl<'l> Execution<'l, '_> {
    pub(super) fn prepare_face<'a, S: Frontier>(&self, patch: FacePatch<'a, S>) -> Result<PreparedFace<'l, 'a, S>> {
        observe(self.cancel)?;
        require(patch.faces.get(patch.slot) == Some(&patch.face)
            && ptr::eq(patch.halves, slice_for_face(patch.starts, patch.directory, patch.face)?))?;
        let region = self.prepare_local(patch.source, patch.halves)?;
        Ok(PreparedFace { origin: patch, region })
    }
}

fn slice_for_face<'a>(starts: &[usize], directory: &'a [u32], face: usize) -> Result<&'a [u32]> {
    let from = *starts.get(face).ok_or_else(rejected)?;
    let to = *starts.get(face + 1).ok_or_else(rejected)?;
    directory.get(from..to).ok_or_else(rejected)
}

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [FacePatch<'_, ()>; 5], [CheckedFrontier<'_, ()>; 3], [Result<PreparedFace<'_, '_, ()>>; 3],
        [Result<(usize, PreparedRegion<'_>)>; 3], [Result<&[u32]>; 3], [CancellationToken<'_>; 3],
    )>() as u64
}
