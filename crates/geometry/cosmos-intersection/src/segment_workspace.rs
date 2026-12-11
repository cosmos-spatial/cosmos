//! 同一预检工作区在端点资格与比较间重新切分；阶段间不保留工作区借用。
use crate::storage::{chunks, slots, work};
use cosmos_numeric::{QuadraticComparisonCapacity, QuadraticWorkspace};

pub(crate) fn comparison<'s>(
    buffer: &'s mut [u32],
    capacity: &QuadraticComparisonCapacity,
) -> QuadraticWorkspace<'s> {
    let c = capacity.comparison_capacity().limb_capacity();
    let r = capacity.workspace_capacity().limb_capacity();
    let (cs, rs) = buffer.split_at_mut(c * 18);
    QuadraticWorkspace {
        comparisons: slots::<9>(cs, c),
        arithmetic: work(chunks::<8>(rs, r)),
    }
}
