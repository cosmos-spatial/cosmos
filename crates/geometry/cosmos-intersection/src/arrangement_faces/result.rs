use super::{
    capacity::{EVIDENCE_RATIONALS, overflow},
    probe_record::{FaceProbeSlot, ProbeReadCapacity},
    storage::prefix,
};
use crate::{
    ArrangementComponents,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticBranch, QuadraticRef, RadicalRef, RationalRef};

pub(super) const END: usize = usize::MAX;

/// 同一骨架批的真实补集面。面 0 为无界面；其余编号只在本视图中解释。
pub struct ArrangementFaces<'o, 's, 'a, 'n, 'd> {
    pub(super) components: &'o ArrangementComponents<'s, 'a, 'n, 'd>,
    pub(super) probes: &'o [FaceProbeSlot],
    pub(super) amplitudes: &'o [u32],
    pub(super) read: ProbeReadCapacity,
    pub(super) cycle_faces: &'o [usize],
    pub(super) cycle_next: &'o [usize],
    pub(super) face_first: &'o [usize],
}

impl<'o, 's, 'a, 'n, 'd> ArrangementFaces<'o, 's, 'a, 'n, 'd> {
    pub fn components(&self) -> &'o ArrangementComponents<'s, 'a, 'n, 'd> {
        self.components
    }
    pub fn face_count(&self) -> usize {
        self.face_first.len()
    }
    pub fn unbounded_face(&self) -> usize {
        0
    }
    pub fn cycle_face(&self, cycle: usize) -> Option<usize> {
        self.cycle_faces.get(cycle).copied()
    }

    /// 左、右面的编号。桥的两侧可以是同一面。O(1)。
    pub fn half_edge_faces(&self, half: usize) -> Option<[usize; 2]> {
        let edge = self.components.half_edge(half)?;
        Some([
            self.cycle_faces[edge.left_cycle],
            self.cycle_faces[edge.right_cycle],
        ])
    }

    /// 遍历一面的所有边界周期。建立及单次读取均为 O(1)。
    pub fn face_boundaries(&self, face: usize) -> Option<FaceBoundaryCycles<'o>> {
        Some(FaceBoundaryCycles {
            next: self.cycle_next,
            current: *self.face_first.get(face)?,
        })
    }

    /// 读取任一分量见证所需的独占工作区布局，O(1)。
    pub fn probe_workspace_layout(&self) -> BufferLayout<u32> {
        self.read.layout
    }

    /// 见证幅值行的有理分量存储许可。
    pub fn probe_component_limit(&self) -> u64 { self.read.value_bits() }

    /// @brief 读取指定分量见证用于暂存规划的实际有理位长。
    /// @return 依次为轴载体系数（四壁及起点 y）、轴段端点（再含起点 x）和命中横坐标
    /// （有理中心及可选根内数，无命中取 1）；越界分量返回 `Ok(None)`。
    /// @note 只核对同批固定槽的规范幅值前缀、符号、非零分母和存储位许可。
    /// 核验仍须调用 [Self::probe] 检查最简形式，并独立验证实际命中与到达侧。
    /// @complexity 至多八个字段，每个 O(1)，无分配，无需 GCD 工作区。
    /// @thread_safety 共享不可变记录，取消及表示错误原传。
    pub fn probe_component_widths(
        &self,
        component: usize,
        cancel: CancellationToken<'_>,
    ) -> Result<Option<[u64; 3]>> {
        observe(cancel)?;
        let Some(record) = self.probes.get(component) else {
            return Ok(None);
        };
        let row = self.probe_row(component)?;
        Ok(Some(record.widths(row, &self.read, cancel)?))
    }

    /// @brief 读取指定分量的隔离矩形、起点和首次命中证据。
    /// @pre 对存在的分量，工作区初始化且覆盖 `probe_workspace_layout`。
    /// @return 超出分量范围返回 `Ok(None)`；几何无命中表示为已读取见证的空 `hit`。
    /// @complexity 至多八个规范值经 GCD 核对，K 为有理分量位长许可，保守 O(K³) 时间和 O(K) 位。
    /// @warning 优先观察取消；短区或数值拒绝按错误返回。
    /// @thread_safety 见证按值返回，仅借本批只读幅值，调用结束即能复用读取工作区。
    pub fn probe(
        &self,
        component: usize,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<Option<FaceProbeEvidence<'o>>> {
        observe(cancel)?;
        let Some(record) = self.probes.get(component) else {
            return Ok(None);
        };
        let workspace = prefix(workspace, self.read.layout.capacity())?;
        let row = self.probe_row(component)?;
        Ok(Some(record.read(row, &self.read, workspace, cancel)?))
    }

    fn probe_row(&self, component: usize) -> Result<&'o [u32]> {
        let width = self.read.value_words().checked_mul(2 * EVIDENCE_RATIONALS).ok_or_else(overflow)?;
        self.amplitudes
            .chunks_exact(width)
            .nth(component)
            .ok_or_else(invalid)
    }

    /// 同次位宽观察新增的固定控制。幅值行及完整读取区由调用方另外计量。
    pub fn probe_width_control_bytes() -> usize {
        core::mem::size_of::<(
            Option<&FaceProbeSlot>, Result<&[u32]>, Result<Option<[u64; 3]>>,
            [usize; 3], CancellationToken<'_>,
        )>() + FaceProbeSlot::width_control_bytes()
    }
}

pub struct FaceBoundaryCycles<'o> {
    next: &'o [usize],
    current: usize,
}

impl FaceBoundaryCycles<'_> {
    /// 一次只读访问，区分合法链尾标记和越界周期。调用方核对每个周期只出现一次。
    pub fn checked_next(&mut self) -> Result<Option<usize>> {
        let cycle = self.current;
        if cycle == END { return Ok(None); }
        self.current = *self.next.get(cycle).ok_or_else(|| Error::new(ErrorCode::CandidateRejected))?;
        Ok(Some(cycle))
    }
}

impl Iterator for FaceBoundaryCycles<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        let cycle = self.current;
        self.current = *self.next.get(cycle)?;
        Some(cycle)
    }
}

/// 本分量探测见证。矩形闭区间按低、高端排列；命中纵坐标等于起点纵坐标。
pub struct FaceProbeEvidence<'o> {
    pub x_bounds: [RationalRef<'o, 'o>; 2],
    pub y_bounds: [RationalRef<'o, 'o>; 2],
    pub start: [RationalRef<'o, 'o>; 2],
    pub hit: Option<FaceProbeHit<'o>>,
    pub refinement_bits: u64,
}

/// 首次命中。到达侧位于 `arrival_half` 的左侧。
/// 根式允许准确的有理平方，只用于探测证据和精确比较。
pub struct FaceProbeHit<'o> {
    pub arrival_half: usize,
    pub target_component: usize,
    pub target_cycle: usize,
    pub(super) center: RationalRef<'o, 'o>,
    pub(super) root: Option<(QuadraticBranch, RationalRef<'o, 'o>)>,
}

impl<'o> FaceProbeHit<'o> {
    pub fn x_parts(
        &self,
    ) -> (
        &RationalRef<'o, 'o>,
        Option<(QuadraticBranch, &RationalRef<'o, 'o>)>,
    ) {
        (
            &self.center,
            self.root.as_ref().map(|(branch, b)| (*branch, b)),
        )
    }

    /// 借出准确的命中横坐标，供借用的根式比较器使用。O(1)。
    pub fn x(&self) -> Result<RadicalRef<'_, 'o, 'o>> {
        match &self.root {
            Some((branch, b)) => RadicalRef::new(&self.center, *branch, b),
            None => Ok((&QuadraticRef::rational(&self.center)).into()),
        }
    }
}
