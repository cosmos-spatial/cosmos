use super::{CheckedArrangementRegion, bind_embedding, verify_budgeted_geometry};
use crate::{CheckedEventEmbedding, error::{observe, overflow, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, ContourClosure, FillRule, MaterialMember::{Inside, Outside}, SourceDirection};
use cosmos_runtime::ResourceLedger;

/// @brief 将填充见证绑定到调用指定规则、同一完整事件和独立核对的真实面。
/// @pre 账目已计入本调用的固定控制、候选和所借对象。请求规则由调用方提供。
/// @post 核对无界锚点、全部子边的绕数方程与每个面的选中位。失败不签发。
/// @complexity 几何检查沿用严格材料的核验。其后 O(C+A+J+E+F) 时间、O(1) 槽，
/// 对应轮廓、原子边、来源出现、子边及面。绕数由锚点和连通对偶图上的全边差唯一确定。
/// @thread_safety 仅借不变候选与事件凭据，独占暂存在返回前归还。
pub fn check_budgeted_arrangement_fill<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    expected_rule: FillRule,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    bind_embedding(candidate, embedding, cancel)?;
    let (rule, windings) = candidate.fill_witness().ok_or_else(rejected)?;
    require(rule == expected_rule)?;
    verify_budgeted_geometry(candidate, ledger, cancel)?;
    certify_windings(candidate, windings, expected_rule, cancel)
}

fn certify_windings<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    windings: &[Option<i64>],
    expected_rule: FillRule,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    verify_windings(candidate, windings, expected_rule, cancel)?;
    observe(cancel)?;
    Ok(CheckedArrangementRegion { candidate })
}

fn verify_windings(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    windings: &[Option<i64>],
    rule: FillRule,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let faces = candidate.faces();
    let skeleton = faces.components();
    let events = skeleton.rotation().events();
    for contour in events.original_contours() {
        observe(cancel)?;
        require(contour.closure == ContourClosure::Closed)?;
    }
    require(windings.len() == faces.face_count() && windings[faces.unbounded_face()] == Some(0))?;
    for (face, value) in windings.iter().enumerate() {
        observe(cancel)?;
        let value = value.ok_or_else(rejected)?;
        let selected = match rule {
            FillRule::EvenOdd => value & 1 == 1,
            FillRule::NonZero => value != 0,
        };
        require(candidate.member(face) == Some(if selected { Inside } else { Outside }))?;
    }
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        // 每条来源出现独立计数。扩宽后比较，可安全拒绝伪造的极值绕数差。
        let (mut forward, mut reverse) = (0u64, 0u64);
        for (_, direction) in events.edge_sources(atom).ok_or_else(rejected)? {
            observe(cancel)?;
            let count = match direction {
                SourceDirection::Forward => &mut forward,
                SourceDirection::Reverse => &mut reverse,
            };
            *count = count.checked_add(1).ok_or_else(overflow)?;
        }
        let expected = i128::from(forward) - i128::from(reverse);
        for edge in skeleton.subedges(atom).ok_or_else(rejected)? {
            observe(cancel)?;
            let half = edge.checked_mul(2).ok_or_else(overflow)?;
            let [left, right] = faces.half_edge_faces(half).ok_or_else(rejected)?;
            let winding = |face| windings.get(face).copied().flatten().map(i128::from).ok_or_else(rejected);
            require(winding(left)? - winding(right)? == expected)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
