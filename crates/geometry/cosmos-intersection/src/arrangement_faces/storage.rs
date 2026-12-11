use super::{height_key::HeightKey, probe_record::FaceProbeSlot};
use crate::{
    overlap_preflight::invalid,
    storage::{chunks, work},
};
use cosmos_foundation::Result;
use cosmos_numeric::{RationalRef, RationalWorkspace};

/// 一条细分子边的闭投影来源。编号只借本次计算的索引域。
#[derive(Clone, Copy, Default)]
pub struct ProbeEdgeSlot {
    pub(super) x: [usize; 2],
    pub(super) y: [ProbeHeightSlot; 2],
    pub(super) upper_arc: bool,
}

/// 纵坐标索引槽。输入前缀由本次调用完整初始化。
#[derive(Clone, Copy)]
pub struct ProbeHeightSlot(pub(super) HeightKey);

impl Default for ProbeHeightSlot {
    fn default() -> Self {
        Self(HeightKey::Vertex(0))
    }
}

/// 独占、完全初始化的暂存及结果。成功视图仅借见证、幅值和三条面索引列。
pub struct ArrangementFaceStorage<'s, 'w> {
    pub edges: &'w mut [ProbeEdgeSlot],
    pub heights: &'w mut [ProbeHeightSlot],
    pub projection_order: &'w mut [usize],
    pub projection_tree: &'w mut [usize],
    pub group_roots: &'w mut [usize],
    pub workspace: &'w mut [u32],
    pub probes: &'s mut [FaceProbeSlot],
    pub amplitudes: &'s mut [u32],
    pub cycle_faces: &'s mut [usize],
    pub cycle_next: &'s mut [usize],
    pub face_first: &'s mut [usize],
}

pub(super) fn prefix<T>(slots: &mut [T], count: usize) -> Result<&mut [T]> {
    slots.get_mut(..count).ok_or_else(invalid)
}

pub(super) fn arithmetic(buffer: &mut [u32], words: usize) -> RationalWorkspace<'_> {
    work(chunks::<8>(buffer, words))
}

pub(super) fn value_bits(signals: &[&RationalRef<'_, '_>]) -> u64 {
    signals
        .iter()
        .map(|r| crate::overlap_preflight::bits(r))
        .max()
        .unwrap_or(1)
}
