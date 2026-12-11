use super::{CancellationToken, Grid, GridArithmetic, GridGeometry, Layout, ResourceLedger,
    Result, capacity, inconsistent, observe};
use crate::GridPointSource;
use crate::grid_export::{input::ExactPoint, source::Ends};
use cosmos_intersection::try_sort;
use cosmos_region_boundary_checker::GridScalar;
use cosmos_runtime::BudgetedScratch;
use core::{cmp::Ordering, mem::size_of};

#[derive(Clone, Copy)]
pub(super) struct Record {
    pub(super) grid: [i64; 2],
    source: GridPointSource,
}

pub(super) fn control_bytes() -> u64 {
    size_of::<([BudgetedScratch<'_, Record>; 4], [BudgetedScratch<'_, usize>; 4],
        [Record; 8], [ExactPoint<'_>; 8], [[i64; 2]; 8], [usize; 48])>() as u64
}

pub(super) fn collect<'l>(
    grid: Grid, source: GridGeometry<'_>, layout: Layout, arithmetic: &mut GridArithmetic<'_, '_>,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<BudgetedScratch<'l, Record>> {
    let mut points = BudgetedScratch::try_allocate(ledger, layout.points.count)?;
    let mut add = |source, point| -> Result<()> {
        observe(cancel)?;
        points.push(Record { grid: quantize(grid, point, arithmetic)?, source })
    };
    for index in 0..source.point_count()? {
        observe(cancel)?;
        add(GridPointSource::Point(index), source.point(index)?)?;
    }
    if source.has_separate_edge_points() {
        for edge in 0..layout.edges.count {
            observe(cancel)?;
            let Ends::New(ends) = source.edge(edge)?.ends else { return Err(inconsistent()); };
            for (end, point) in ends.into_iter().enumerate() {
                add(GridPointSource::EdgeEndpoint { edge, end }, point)?;
            }
        }
    }
    if let GridGeometry::WireSet(wire) = source {
        for edge in 0..layout.edges.count {
            observe(cancel)?;
            let count = wire.edge(edge).ok_or_else(inconsistent)?.subinterval_count();
            for subinterval in 0..count {
                let piece = wire.subinterval(edge, subinterval).ok_or_else(inconsistent)?;
                for (end, point) in piece.endpoints.into_iter().enumerate() {
                    add(GridPointSource::WireSubintervalEndpoint { edge, subinterval, end },
                        point.0.map(|axis| GridScalar::Quadratic(axis.into())))?;
                }
            }
        }
    }
    if points.as_slice().len() != layout.points.count { return Err(inconsistent()); }
    Ok(points)
}

pub(super) fn quantize(grid: Grid, [x, y]: ExactPoint<'_>, arithmetic: &mut GridArithmetic<'_, '_>) -> Result<[i64; 2]> {
    let [ox, oy] = grid.origin_nm();
    let pitch = grid.pitch_nm();
    Ok([arithmetic.round(x, ox, pitch)?, arithmetic.round(y, oy, pitch)?])
}

/// @brief 将同格段排序并标注真实同点组，保留源次序和独立格点定位目录。
/// @complexity P 为全部点出现。堆排序在最坏 O(P log(P+1)) 次比较内完成；
/// 先按格号筛选，仅同格内调用真值比较。后续两趟连续扫描 O(P)，暂存 P 个索引。
pub(super) fn write(
    source: GridGeometry<'_>, records: &BudgetedScratch<'_, Record>, layout: Layout, words: &mut [u64],
    arithmetic: &mut GridArithmetic<'_, '_>, cancel: CancellationToken<'_>, ledger: &ResourceLedger,
) -> Result<()> {
    let records = records.as_slice();
    let mut order = BudgetedScratch::try_allocate(ledger, records.len())?;
    for (id, record) in records.iter().enumerate() {
        observe(cancel)?;
        order.push(id)?;
        let [tag, a, b, c] = match record.source {
            GridPointSource::Point(index) => [0, index as u64, 0, 0],
            GridPointSource::EdgeEndpoint { edge, end } => [1, edge as u64, end as u64, 0],
            GridPointSource::WireSubintervalEndpoint { edge, subinterval, end } =>
                [2, edge as u64, subinterval as u64, end as u64],
        };
        let [x, y] = record.grid;
        *layout.points.row(words, id) = [x as u64, y as u64, id as u64, 0, tag, a, b, c];
    }
    let order = order.as_mut_slice();
    try_sort(order, |&a, &b| {
        observe(cancel)?;
        let by_grid = records[a].grid.cmp(&records[b].grid);
        if by_grid != Ordering::Equal { return Ok(by_grid); }
        let by_point = compare(source, records[a].source, records[b].source, arithmetic)?;
        Ok(by_point.then(a.cmp(&b)))
    })?;
    let mut first = 0;
    while first < order.len() {
        observe(cancel)?;
        let grid = records[order[first]].grid;
        let mut stop = first + 1;
        let mut identity = order[first];
        let mut merged = false;
        while stop < order.len() && records[order[stop]].grid == grid {
            observe(cancel)?;
            let current = order[stop];
            if compare(source, records[identity].source, records[current].source, arithmetic)? != Ordering::Equal {
                merged = true;
                identity = current;
            }
            layout.points.row(words, current)[2] = identity as u64;
            stop += 1;
        }
        for (j, &id) in order.get(first..stop).ok_or_else(capacity)?.iter().enumerate() {
            observe(cancel)?;
            layout.points.row(words, id)[3] = u64::from(merged);
            layout.order.row(words, first + j)[0] = id as u64;
        }
        first = stop;
    }
    Ok(())
}

fn compare(
    source: GridGeometry<'_>, a: GridPointSource, b: GridPointSource, arithmetic: &mut GridArithmetic<'_, '_>,
) -> Result<Ordering> {
    if a == b { return Ok(Ordering::Equal); }
    if matches!(source, GridGeometry::PointSet(_) | GridGeometry::WireSet(_) | GridGeometry::Region(_))
        && let (GridPointSource::Point(a), GridPointSource::Point(b)) = (a, b)
    {
        // 这些已发布点目录已按真值字典序严格去重。
        return Ok(a.cmp(&b));
    }
    let [a, b] = [read(source, a)?, read(source, b)?];
    let x = arithmetic.compare(a[0], b[0])?;
    if x == Ordering::Equal { arithmetic.compare(a[1], b[1]) } else { Ok(x) }
}

fn read(source: GridGeometry<'_>, point: GridPointSource) -> Result<ExactPoint<'_>> {
    match point {
        GridPointSource::Point(index) => source.point(index),
        GridPointSource::EdgeEndpoint { edge, end } => {
            let Ends::New(points) = source.edge(edge)?.ends else { return Err(inconsistent()); };
            points.get(end).copied().ok_or_else(inconsistent)
        }
        GridPointSource::WireSubintervalEndpoint { edge, subinterval, end } => {
            let GridGeometry::WireSet(wire) = source else { return Err(inconsistent()); };
            let piece = wire.subinterval(edge, subinterval).ok_or_else(inconsistent)?;
            let point = piece.endpoints.get(end).ok_or_else(inconsistent)?;
            Ok(point.0.map(|axis| GridScalar::Quadratic(axis.into())))
        }
    }
}
