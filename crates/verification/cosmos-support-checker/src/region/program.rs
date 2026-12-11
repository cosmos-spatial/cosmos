use super::{CheckedArrangementRegion, bind_embedding, verify_budgeted_geometry};
use crate::{
    CheckedEventEmbedding, complete_events::slots, error::{observe, overflow, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArrangementMaterial, ContourClosure, EventMerge, MaterialBooleanOperation::{self, Difference, Intersection, SymmetricDifference, Union},
    MaterialDualNode, MaterialMember::{Inside, Outside}, MaterialProgram, MaterialStep, RefinedHalfEdgeView,
    SourceDirection, walk_material_dual,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{mem::size_of, ptr};

mod closure;
mod ordered;

/// 稀疏闭路、真面验证与有序链核验的定长控制。批量记录由同一账目动态登记。
pub fn material_program_check_control_bytes() -> Result<u64> {
    let local = size_of::<(
        [MaterialProgram<'_>; 4], [MaterialStep; 3], [Option<RefinedHalfEdgeView>; 3],
        [Result<CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>>; 3],
        [BudgetedScratch<'_, MaterialDualNode>; 2], [BudgetedScratch<'_, usize>; 5],
        [BudgetedScratch<'_, bool>; 3], [CancellationToken<'_>; 8],
        [usize; 28], [i128; 12], [Result<()>; 8],
    )>() as u64;
    [closure::control_bytes(), ordered::control_bytes()].into_iter()
        .try_fold(local, |sum, extra| sum.checked_add(extra as u64).ok_or_else(overflow))
}

/// @brief 核对实际面材料与已绑定原轮廓角色、出现权重或完整有序指令。
/// @pre authoritative 来自本调用实际发布对象，已按真实身份绑定角色及全部出现。
/// 调用已登记固定控制及活借用。候选需要绑定同一已核混合嵌入。
/// @post 除独立核对骨架和真面外，逐顶点核实每个实际角色闭合，逐边确认真实面及带符号来源。
/// 批量规则复核每面覆盖数及全部子边差，有序链另用最后强制位和其后翻转奇偶重新求值。
/// @complexity F 真面、E 子边、S 子边来源、M 指令、J 树边实际展开命中。
/// 除独立几何检查，时间 O(F+E+S log(S+1)+M+J log(M+1))，暂存 O(F+S+M+R) 槽，
/// R 为唯一角色数。只记录实际来源，逐面不保存全角色向量。
/// @thread_safety 输入不可变，所有临时区独占且在签发前归还。
pub fn check_budgeted_arrangement_program<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    roles: &[usize], role_count: usize, authoritative: MaterialProgram<'_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    bind_embedding(candidate, embedding, cancel)?;
    require(ptr::eq(roles, candidate.contour_owners()) && role_count == candidate.input_count())?;
    let (actual, counts) = candidate.program_witness().ok_or_else(rejected)?;
    bind_program(actual, authoritative, cancel)?;
    let original = embedding.events().original_contours();
    require(roles.len() == original.len())?;
    for (contour, &role) in original.iter().zip(roles) {
        observe(cancel)?;
        require(role < role_count && contour.closure == ContourClosure::Closed)?;
    }
    verify_budgeted_geometry(candidate, ledger, cancel)?;
    let mut checked_program = None;
    if let MaterialProgram::Count { operation, multiplicities, occurrences } = authoritative {
        verify_count_members(candidate, counts, operation, multiplicities, occurrences, cancel)?;
        checked_program = Some((multiplicities, counts));
    }
    closure::verify(candidate, checked_program, ledger, cancel)?;
    match authoritative {
        MaterialProgram::Count { .. } => {
            // 在无界零向量上追踪每个实际角色的 0/1 跳变。顶点闭路证明把树积分扩展到全图。
            visit_role_states(candidate, ledger, cancel, |_, _| Ok(()))?;
        }
        MaterialProgram::Chain { steps } => {
            require(counts.is_empty() && !steps.is_empty() && steps[0].operation == Union)?;
            ordered::verify(candidate, steps, ledger, cancel)?;
        }
    }
    observe(cancel)?;
    Ok(CheckedArrangementRegion { candidate })
}

fn bind_program(actual: MaterialProgram<'_>, expected: MaterialProgram<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    match (actual, expected) {
        (MaterialProgram::Count { operation: a, multiplicities: aw, occurrences: am },
         MaterialProgram::Count { operation: b, multiplicities: bw, occurrences: bm }) => {
            require(a == b && am == bm && ptr::eq(aw, bw))
        }
        (MaterialProgram::Chain { steps: a }, MaterialProgram::Chain { steps: b }) => require(ptr::eq(a, b)),
        _ => Err(rejected()),
    }
}

fn verify_count_members(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    counts: &[Option<i64>], operation: MaterialBooleanOperation, weights: &[usize], occurrences: usize,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let faces = candidate.faces();
    require(counts.len() == faces.face_count() && counts.get(faces.unbounded_face()) == Some(&Some(0))
        && weights.len() == candidate.input_count())?;
    let mut total = 0usize;
    for &weight in weights {
        observe(cancel)?;
        require(weight > 0)?;
        total = total.checked_add(weight).ok_or_else(overflow)?;
    }
    require(total == occurrences && (operation != Intersection || total != 0) && operation != Difference)?;
    for (face, &count) in counts.iter().enumerate() {
        observe(cancel)?;
        let count = usize::try_from(count.ok_or_else(rejected)?).map_err(|_| rejected())?;
        require(count <= total)?;
        let value = match operation {
            Union if count > 0 => Inside,
            Intersection if count == total => Inside,
            SymmetricDifference if count & 1 == 1 => Inside,
            _ => Outside,
        };
        require(candidate.member(face) == Some(value))?;
    }
    Ok(())
}

fn role(events: &EventMerge<'_, '_, '_, '_, '_>, roles: &[usize], source: usize) -> Result<usize> {
    let contour = events.source(source).ok_or_else(rejected)?.contour();
    roles.get(contour).copied().ok_or_else(rejected)
}

/// 独立读回所有树边的实际角色和方向。回退用同一物理半边的反向跳变。
fn visit_role_states(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    mut change: impl FnMut(usize, Option<(usize, bool)>) -> Result<()>,
) -> Result<()> {
    let faces = candidate.faces();
    let skeleton = faces.components();
    let events = skeleton.rotation().events();
    let mut state = slots::<bool>(ledger, candidate.input_count(), cancel)?;
    walk_material_dual(faces, slots(ledger, faces.face_count(), cancel)?.as_mut_slice(),
        slots(ledger, faces.face_count(), cancel)?.as_mut_slice(), cancel, |face, crossing| {
        if let Some((half, entering)) = crossing {
            let directed = if entering { half } else { half ^ 1 };
            require(faces.half_edge_faces(directed).ok_or_else(rejected)?[1] == face)?;
            let claims = skeleton.sources(directed).ok_or_else(rejected)?;
            // skeleton.sources 已转换到当前跨边半边方向，反向覆盖进入材料。
            for (id, direction) in claims {
                observe(cancel)?;
                let role = role(events, candidate.contour_owners(), id)?;
                let active = state.as_mut_slice().get_mut(role).ok_or_else(rejected)?;
                let now = direction == SourceDirection::Reverse;
                require(*active != now)?;
                *active = now;
                change(face, Some((role, now)))?;
            }
            if !entering { return Ok(()); }
        }
        change(face, None)
    })?;
    for &inside in state.as_slice() {
        observe(cancel)?;
        require(!inside)?;
    }
    Ok(())
}
