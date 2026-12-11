use crate::{CdtInput, Triangulation, capacity, exact, observe, require, result, sources};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_runtime::ResourceLedger;
use cosmos_triangulation::{Candidate, MeshDimension, NONE};
use core::mem::size_of;

#[cfg(test)]
mod tests;

const LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// @brief 把已发布 P0 共面站点构成自持的无约束 Delaunay 网。
/// @return 空集、孤点和共线链按各自维度表示。满维网有有限逆时针面及其凸包边界。
/// @complexity N 站点，构网与独立核验 O(N log N) 时间、O(N) 存储。
/// @thread_safety 不修改输入。暂存清理后观察取消，再一次移交已核载荷。
pub fn delaunay(input: &PointSet, cancel: CancellationToken<'_>, outer: u64) -> Result<Triangulation> {
    observe(cancel).map_err(cancel_at(ErrorStage::InputValidation))?;
    let ledger = admit(|| input.borrowed_bytes(), outer, cancel)?;
    run_delaunay(input, &ledger, cancel, || {})
}

/// @brief 一个简单线段外环及零个或多个严格内孔的 P0 材料约束 Delaunay 网。
/// @param[in] input 环隐式闭合，方向自选；相邻同向共线分边按原边号保留。
/// @return 保留有限环境三角形及其材料标记。自交、孔碰撞、折返与非严格内孔返回合同错误。
/// @thread_safety 借用不可变原环。从同一受控账目一次发布完整自持结果。
pub fn constrained_delaunay(input: CdtInput<'_>, cancel: CancellationToken<'_>, outer: u64) -> Result<Triangulation> {
    let input_stage = cancel_at(ErrorStage::InputValidation);
    observe(cancel).map_err(input_stage)?;
    let count = input.count(cancel).map_err(input_stage)?;
    let ledger = admit(|| input.borrowed_bytes(count), outer, cancel)?;
    run_cdt(input, count, &ledger, cancel, || {})
}

fn admit(borrowed: impl FnOnce() -> Result<u64>, outer: u64, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    observe(cancel).map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    ResourceLedger::new(borrowed()?, control(outer)?, LIMIT, LIMIT)
}

fn run_cdt(input: CdtInput<'_>, count: usize, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce()) -> Result<Triangulation> {
    let outcome = prepare_cdt(input, count, ledger, cancel).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare_cdt<'l>(input: CdtInput<'_>, count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<result::Prepared<'l>> {
    let (mesh, ids) = check_cdt(input, count, ledger, cancel)?;
    result::prepare(ledger, mesh, ids.as_slice(), cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))
}

/// 同次账目内已核对原输入的 CDT 材料。字段封闭，仅按值读取真实材料三角。
pub struct AccountedMaterialMesh<'l> { mesh: Candidate<'l>, count: usize }

impl AccountedMaterialMesh<'_> {
    pub fn material_count(&self) -> usize { self.count }

    /// 每个有限三角只观察一次。孔内外三角返回空项，供调用方逐项观察取消。
    pub fn triangles(&self) -> impl Iterator<Item = Option<[Point; 3]>> + '_ {
        let points = self.mesh.points.as_slice();
        self.mesh.triangles.as_slice().iter().map(|triangle| {
            triangle.material.then(|| triangle.vertices.map(|id| points[id as usize]))
        })
    }
}

/// @brief 向同账消费者提供已检 CDT，持续计量候选载荷，未取得中间发布对象。
/// @pre count 来自该批 CdtInput::count。原借用和 accounted_cdt_control 已入账。
pub fn accounted_material_mesh<'l>(
    input: CdtInput<'_>, count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<AccountedMaterialMesh<'l>> {
    let (mesh, sources) = check_cdt(input, count, ledger, cancel)?;
    drop(sources);
    let count = count.checked_add(input.holes.len().checked_mul(2).ok_or_else(capacity)?).ok_or_else(capacity)? - 2;
    Ok(AccountedMaterialMesh { mesh, count })
}

fn check_cdt<'l>(input: CdtInput<'_>, count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>)
    -> Result<(Candidate<'l>, cosmos_runtime::BudgetedScratch<'l, [u32;3]>)> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mesh = cosmos_triangulation::cdt(ledger, input, count, cancel).map_err(construct)?;
    exact::verify(&mesh, MeshDimension::Area, ledger, cancel).map_err(validate)?;
    let ids = sources::verify(&mesh, input, count, ledger, cancel).map_err(validate)?;
    Ok((mesh, ids))
}

fn run_delaunay(input: &PointSet, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce()) -> Result<Triangulation> {
    let outcome = prepare_delaunay(input, ledger, cancel).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare_delaunay<'l>(input: &PointSet, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<result::Prepared<'l>> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mesh = cosmos_triangulation::delaunay(ledger, input, cancel).map_err(construct)?;
    validate_delaunay(&mesh, input, ledger, cancel)?;
    result::prepare(ledger, mesh, &[], cancel).map_err(construct)
}

fn validate_delaunay(mesh: &Candidate<'_>, input: &PointSet, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let validate = cancel_at(ErrorStage::CandidateValidation);
    observe(cancel).map_err(validate)?;
    let dimension = exact::sites(mesh, input, cancel).map_err(validate)?;
    for edge in mesh.edges.as_slice() {
        observe(cancel).map_err(validate)?;
        require(edge.source == NONE && !edge.material_left)?;
    }
    for triangle in mesh.triangles.as_slice() {
        observe(cancel).map_err(validate)?;
        require(triangle.material)?;
    }
    exact::verify(mesh, dimension, ledger, cancel).map_err(validate)
}

/// 阶段映射只补齐本职责受理的取消，既有上下文和其他错误原样传递。
fn cancel_at(stage: ErrorStage) -> impl Fn(Error) -> Error + Copy {
    move |mut error| {
        if error.code == ErrorCode::Cancelled && error.stage.is_none() {
            error.stage = Some(stage);
        }
        error
    }
}

fn control(outer: u64) -> Result<u64> {
    [outer, cosmos_triangulation::control_bytes(), exact::control_bytes(), sources::control_bytes(), cosmos_runtime::resource_entry_control_cost::<u64>()?,
        cosmos_runtime::shared_result_control_cost::<u64>()?, size_of::<([Result<Triangulation>; 4], [result::Prepared<'_>; 4], [usize; 85], [CancellationToken<'_>; 12])>() as u64]
        .into_iter().try_fold(0u64, |a,b| a.checked_add(b).ok_or_else(capacity))
}

/// 完整候选构造与独立检查的固定控制。上层另计其回调和结果保留。
pub fn accounted_cdt_control() -> Result<u64> {
    control(size_of::<([AccountedMaterialMesh<'_>; 4], [cosmos_runtime::BudgetedScratch<'_, [u32;3]>; 3], [[Point;3]; 4])>() as u64)
}
