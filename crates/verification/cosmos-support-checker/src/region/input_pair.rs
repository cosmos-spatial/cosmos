use super::{
    CheckedArrangementRegion, RegionCheckStorage, RegionOwnership, check_budgeted_arrangement_region, material, verify_arrangement_region,
};
use crate::{CheckedEventEmbedding, error::{observe, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArrangementMaterial;
use cosmos_runtime::ResourceLedger;

type Material<'s> = ArrangementMaterial<'s, 's, 's, 's, 's, 's>;
type CheckedRegion<'s> = CheckedArrangementRegion<'s, 's, 's, 's, 's, 's, 's>;

/// @brief 核对同批输入 0 和 1 的实际材料，仅核对一次共用几何。
/// @pre `owners` 来自本次原轮廓归属。独占区按 A 的 `region_check_capacity` 准备。
/// @post 两凭据分别借实际候选。B 共享 A 已检查的不可变面对象，并独立通过归属、
/// 贡献、半边判据和全部面成员检查。任何失败不返回凭据。
/// @complexity 几何成本同单次检查，额外工作随 B 的原轮廓、原子边、来源、半边和面数线性增长。
/// @thread_safety 无分配和共享可写状态，返回后可重借工作区。
pub fn verify_arrangement_input_pair<'s>(
    [a, b]: [&'s Material<'s>; 2],
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize],
    work: RegionCheckStorage<'_>,
    cancel: CancellationToken<'_>,
) -> Result<[CheckedRegion<'s>; 2]> {
    let checked_a = verify_arrangement_region(a, embedding, RegionOwnership {
        contour_owners: owners, input_count: 2, input: 0,
    }, work, cancel)?;
    verify_second(checked_a, b, owners, cancel)
}

/// 使用同一次发布调用的独占账目核对两个实际材料。共用几何只规划和申请一次。
/// 成功绑定有序材料。错误保持各自类别，几何暂存在返回前归还。
pub fn check_budgeted_arrangement_input_pair<'s>(
    [a, b]: [&'s Material<'s>; 2],
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<[CheckedRegion<'s>; 2]> {
    let checked_a = check_budgeted_arrangement_region(a, embedding, RegionOwnership {
        contour_owners: owners, input_count: 2, input: 0,
    }, ledger, cancel)?;
    verify_second(checked_a, b, owners, cancel)
}

fn verify_second<'s>(
    checked_a: CheckedRegion<'s>, b: &'s Material<'s>, owners: &[usize], cancel: CancellationToken<'_>,
) -> Result<[CheckedRegion<'s>; 2]> {
    observe(cancel)?;
    // 同一面对象不可变地借用已核几何，事件版本相同本身不足以共享真实面的结论。
    require(core::ptr::eq(checked_a.material().faces(), b.faces()))?;
    material::verify_binding(b, RegionOwnership {
        contour_owners: owners, input_count: 2, input: 1,
    }, cancel)?;
    material::verify(b, cancel)?;
    observe(cancel)?;
    Ok([checked_a, CheckedArrangementRegion { candidate: b }])
}
