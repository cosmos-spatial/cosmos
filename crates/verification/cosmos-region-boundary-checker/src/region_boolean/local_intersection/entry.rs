use super::{projection::{CheckedSources, Directory}, selection::{self, CheckedSelection, Selection},
    super::{Execution, Intersection, PreparedRegion, PublishedRegion}};
use cosmos_foundation::Result;
use core::mem::size_of;

pub(in crate::region_boolean) fn admits(inputs: [&PublishedRegion; 2]) -> bool {
    selection::large_role(inputs).is_some()
}

/// @brief 在同一调用内核验局部来源，按原左右角色进行完整精确排列和发布准备。
/// @pre 线弧域正则交。原冻结持有者、固定控制和随后同时存活的暂存共用一个账目。
/// @return 资格不足走原策略。选择之后的核验、预算、取消或几何错误终止本次调用。
/// @complexity E 为原边数，R 为实际保留及窗口边数。O(E) 定宽筛选后执行 R 边的通用排列；
/// 局部目录占 O(R) 槽，解析载体、根式及交点均沿通用的精确表示。
/// @thread_safety 只读原区域。候选和所有检查暂存于同步返回前归还。
pub(in crate::region_boolean) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], execute: &Execution<'l, '_>, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let Some(candidate) = Selection::plan(inputs, execute.ledger, execute.cancel)? else { return Ok(None); };
    let selection = candidate.verify(inputs, execute.cancel)?;
    let directory = Directory::build(&selection, execute.cancel)?;
    let sources = directory.verify(&selection, execute.cancel)?;
    execute.adapt_local(inputs, &sources, |a, b| {
        execute.prepare_boolean_with(a, b, Intersection, before_freeze)
    }).map(Some)
}

/// 选择证据和压缩目录直到本次通用冻结核验返回才释放，故此控制叠加到通用费用。
pub(in crate::region_boolean) fn control_bytes() -> u64 {
    (selection::control_bytes() + super::projection::control_bytes() + size_of::<(
        [CheckedSelection<'_, '_>; 2], [CheckedSources<'_, '_>; 2], [[&PublishedRegion; 2]; 5],
        [Result<Option<PreparedRegion<'_>>>; 3], [&Execution<'_, '_>; 3],
        [Result<PreparedRegion<'_>>; 2], [&mut dyn FnMut(&mut [u32]); 2],
        [usize; 18], [Result<usize>; 2],
    )>()) as u64
}
