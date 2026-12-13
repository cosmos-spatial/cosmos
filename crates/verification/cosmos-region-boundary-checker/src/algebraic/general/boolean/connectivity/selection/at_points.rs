//! 用同一次已核连通查询确定点位和选面。所有中间编号都止于本次调用。
use super::*;
use RegionComponentLocation as Hit;
use RegionSeedSelection as Seeds;
use cosmos_pointset_checker::Point;

#[cfg(test)]
mod tests;

/// @brief 按原序 P0 点提取开分量闭包、闭材料、孔或填孔后的材料。
/// @pre 已发布普通或代数材料和同坐标系的点。outer 已扣除材料、点切片和取消状态。
/// @post 返回自持的精确区域。首个不适用的点报原序号，取消或失败不交付部分区域。
/// @complexity 单侧连通和选面各一次，整批定位一次。额外暂存及编号核对线性于点数。
/// 另计实际候选、命中、嵌套和数值位长，稠密情况仍可能二次。
/// @thread_safety 同步只读，三个阶段分别封账，第二、三阶段借用同一份连通目录。
pub fn published_region_at_points(
    input: Input<'_>, request: Seeds<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let fixed = outer.checked_add(control()).ok_or_else(capacity_error)?;
    let points = request.points();
    let resident = fixed.checked_add(size_of_val(points) as u64).ok_or_else(capacity_error)?;
    let index = published_region_connectivity(input, cancel, resident)?;
    if matches!(request, Seeds::FillAllHoles) {
        return index.select(Pick::FillAllHoles, cancel, fixed);
    }
    // 原几何和点从未换手。此处实际用于定位的目录也是下方选面的唯一来源。
    let rows = index.locate_batch(points, cancel, fixed)?;
    let ledger = budget_at(&index, request, &rows, cancel, fixed, WORKING_SET_LIMIT)?;
    let ready = prepare_at(&index, request, &rows, cancel, &ledger);
    finish(ready, cancel, &ledger, || {})
}

/// 三阶段移动、错误返回及编号核销期间同时存活的局部控制。选面共用的控制另计。
fn control() -> u64 {
    size_of::<(
        [Seeds<'_>; 8], [Pick<'_>; 6], [Hit<'_>; 6], [Input<'_>; 3], [&[Point]; 5],
        [Result<PublishedRegionConnectivity<'_>>; 3], [Result<RegionComponentLocations<'_>>; 3],
        [Result<PublishedAlgebraicRegion>; 3], [Result<Option<PreparedResult<'_, u32>>>; 3],
        [CancellationToken<'_>; 6], [Result<BudgetedScratch<'_, usize>>; 3], [usize; 28],
        [Result<ResourceLedger>; 2], [ResourceLedger; 2],
    )>() as u64
}

fn budget_at(
    index: &PublishedRegionConnectivity<'_>, request: Seeds<'_>, rows: &RegionComponentLocations<'_>,
    cancel: CancellationToken<'_>, fixed: u64, limit: u64,
) -> Result<ResourceLedger> {
    let extra = (size_of_val(request.points()) as u64)
        .checked_add(size_of_val(rows) as u64)
        .and_then(|v| v.checked_add(rows.allocation_bytes())).ok_or_else(capacity_error)?;
    selection_budget(index, extra, cancel, fixed, limit)
}

fn prepare_at<'l>(
    index: &PublishedRegionConnectivity<'_>, request: Seeds<'_>, rows: &RegionComponentLocations<'_>,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    require(rows.len() == request.points().len())?;
    let mut ids = BudgetedScratch::try_allocate(ledger, rows.len())?;
    for pos in 0..rows.len() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let hit = rows.get(pos).ok_or_else(rejected)?;
        let id = match (request, hit) {
            (Seeds::Interiors(_), Hit::Interior { interior, .. }) => interior,
            (Seeds::Closed(_), Hit::Interior { closed, .. } | Hit::Boundary { closed, .. }) => closed,
            (Seeds::Holes(_) | Seeds::FillHoles(_), Hit::Complement { complement }) if complement != 0 => complement,
            _ => return Err(Error {
                code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: Some(pos as u64),
            }),
        };
        ids.push(id)?;
    }
    let pick = match request {
        Seeds::Interiors(_) => Pick::Interiors(ids.as_slice()),
        Seeds::Closed(_) => Pick::Closed(ids.as_slice()),
        Seeds::Holes(_) => Pick::Holes(ids.as_slice()),
        Seeds::FillHoles(_) => Pick::FillHoles(ids.as_slice()),
        Seeds::FillAllHoles => return Err(rejected()),
    };
    verify_request(request, rows, pick, cancel)?;
    // prepare 以实际覆盖核销请求和全部未选分量。返回的准备结果不借用局部编号。
    prepare(index, pick, cancel, ledger)
}

/// 从实际传给选面的请求反查冻结点位。空列也要核对操作，避免取孔被错当成填孔。
fn verify_request(
    request: Seeds<'_>, rows: &RegionComponentLocations<'_>, pick: Pick<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(matches!((pick, request),
        (Pick::Interiors(_), Seeds::Interiors(_)) | (Pick::Closed(_), Seeds::Closed(_))
        | (Pick::Holes(_), Seeds::Holes(_)) | (Pick::FillHoles(_), Seeds::FillHoles(_))
    ))?;
    require(pick.ids().len() == rows.len() && rows.len() == request.points().len())?;
    for (pos, &id) in pick.ids().iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let valid = match rows.get(pos).ok_or_else(rejected)? {
            Hit::Complement { complement } => {
                matches!(pick, Pick::Holes(_) | Pick::FillHoles(_)) && id > 0 && id == complement
            }
            Hit::Boundary { closed, .. } => matches!(pick, Pick::Closed(_)) && id == closed,
            Hit::Interior { interior, closed } => match pick {
                Pick::Interiors(_) => id == interior,
                Pick::Closed(_) => id == closed,
                _ => false,
            },
        };
        require(valid)?;
    }
    Ok(())
}
