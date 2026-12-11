use super::{coverage::Endpoint, difference::Cut, operation::Operation, super::control::input_control_bytes};
use crate::{PublishedSupport, error::overflow, publish::PreparedSupport, raw_publish::contour_support_control_bytes};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    CanonicalCarrier, ContourInput, FragmentBoundsSlot, FragmentCandidateCapacity,
    FragmentCandidateWorkspace, OverlapComponent, OverlapComponents, PointInput, PrimitiveFragment,
    RationalCircleInput, SameCarrierOverlapCapacity, SameCircleArcsInput, SameLineSegmentsInput, SupportPredicates,
};
use cosmos_numeric::QuadraticComparisonCapacity;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, iter::Zip, mem::size_of, ops::ControlFlow, slice::Iter};

/// 并集只重借规范边、组织单片段轮廓并核对来源身份。事件、检查、冻结及取消沿用发布额度。
pub(super) fn union_control_bytes() -> Result<u64> {
    let entry = size_of::<(
        [[&PublishedSupport; 2]; 5], [CancellationToken<'_>; 6], [&ResourceLedger; 6],
        [Result<PreparedSupport<'_>>; 3], [Result<PublishedSupport>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 5], [&[ContourInput<'_, '_, '_>]; 2],
        BudgetedScratch<'_, ContourInput<'_, '_, '_>>, Result<BudgetedScratch<'_, ContourInput<'_, '_, '_>>>,
        [ContourInput<'_, '_, '_>; 2], Iter<'_, PrimitiveFragment<'_, '_, '_>>,
        Zip<Iter<'_, PrimitiveFragment<'_, '_, '_>>, Iter<'_, ContourInput<'_, '_, '_>>>,
        [Result<u64>; 3], [Result<()>; 3], [usize; 8],
    )>();
    let local = u64::try_from(entry + input_control_bytes()).map_err(|_| overflow())?;
    contour_support_control_bytes()?.checked_add(local).ok_or_else(overflow)
}

/// 沿用原始发布的事件、数值叶、冻结、取消状态和 Runtime 控制份额；加上本入口的活跃层。
/// 动态数组、地址所指的两输入、算术槽和取得的共享块由同一账目另计。
pub(super) fn control_bytes(operation: Operation) -> Result<u64> {
    let entry = size_of::<(
        [[&PublishedSupport; 2]; 3], [CancellationToken<'_>; 4], [&ResourceLedger; 4],
        [Result<PreparedSupport<'_>>; 2], [Result<PublishedSupport>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 4], [Result<u64>; 3], [usize; 8],
        BudgetedScratch<'_, PrimitiveFragment<'_, '_, '_>>, BudgetedScratch<'_, ContourInput<'_, '_, '_>>,
        Result<BudgetedScratch<'_, PrimitiveFragment<'_, '_, '_>>>, [ContourInput<'_, '_, '_>; 2],
        [Operation; 6], [bool; 4],
    )>();
    // 提取和核对串行。闭盒控制仅计算扩展的双树与窄阶段，公共几何叶沿用发布额度。
    let selection = 5 * size_of::<BudgetedScratch<'_, usize>>() + size_of::<(
        [Result<FragmentCandidateCapacity>; 2], [FragmentCandidateWorkspace<'_>; 3],
        [Result<SameCarrierOverlapCapacity>; 2], [Result<SupportPredicates<'_, '_>>; 2],
        Result<SameLineSegmentsInput<'_, '_, '_>>, Result<SameCircleArcsInput<'_, '_, '_>>,
        [PrimitiveFragment<'_, '_, '_>; 4], [FragmentBoundsSlot; 2],
        [Result<OverlapComponents<'_, '_, '_>>; 2], [OverlapComponent<'_, '_, '_>; 3],
        [&mut [usize]; 4], [&[usize]; 4], [&mut [u32]; 4], [Result<ControlFlow<()>>; 5],
        [CanonicalCarrier<'_, '_, '_>; 4], [Result<Ordering>; 4], [usize; 24],
        [&mut BudgetedScratch<'_, PrimitiveFragment<'_, '_, '_>>; 2], [Result<()>; 3],
    )>();
    let producer = match operation {
        Operation::Intersection => selection,
        Operation::Difference | Operation::SymmetricDifference => cut_owner_bytes() + selection.max(gap_generation_bytes()),
    };
    let local = u64::try_from(entry + input_control_bytes() + producer.max(coverage_control_bytes()))
        .map_err(|_| overflow())?;
    contour_support_control_bytes()?.checked_add(local).ok_or_else(overflow)
}

pub(in crate::support_intersection) fn coverage_control_bytes() -> usize {
    size_of::<(
        BudgetedScratch<'_, Endpoint<'_, '_, '_>>, BudgetedScratch<'_, u32>,
        [Result<QuadraticComparisonCapacity>; 2], [Result<SupportPredicates<'_, '_>>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 6], [PrimitiveFragment<'_, '_, '_>; 2],
        [Endpoint<'_, '_, '_>; 4], [&[Endpoint<'_, '_, '_>]; 4], [&mut [u32]; 4],
        [CanonicalCarrier<'_, '_, '_>; 4], [Result<Ordering>; 5], [[usize; 3]; 4], [usize; 16],
        [Operation; 3],
    )>()
}

/// 扣段拥有者在闭盒访问和缺口生成期间均活跃，返回覆盖核对前实际归还。
fn cut_owner_bytes() -> usize {
    size_of::<(
        BudgetedScratch<'_, Cut<'_, '_, '_>>, Result<BudgetedScratch<'_, Cut<'_, '_, '_>>>,
        [&mut BudgetedScratch<'_, Cut<'_, '_, '_>>; 2], [Cut<'_, '_, '_>; 2],
    )>()
}

fn gap_generation_bytes() -> usize {
    size_of::<(
        BudgetedScratch<'_, u32>, [Result<QuadraticComparisonCapacity>; 2],
        [Result<SupportPredicates<'_, '_>>; 2], [Result<Ordering>; 6],
        [PrimitiveFragment<'_, '_, '_>; 4], [PointInput<'_, '_, '_>; 12],
        [Option<RationalCircleInput<'_, '_, '_>>; 4],
        [Result<BudgetedScratch<'_, PrimitiveFragment<'_, '_, '_>>>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 4],
        [&mut [Cut<'_, '_, '_>]; 4], [&Cut<'_, '_, '_>; 4],
        core::iter::Peekable<core::slice::Iter<'_, Cut<'_, '_, '_>>>,
        [usize; 16], [bool; 4],
    )>()
}
