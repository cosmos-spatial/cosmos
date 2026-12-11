use crate::{NONE, arena::Arena, capacity, divide, geometry::orientation, observe, snapshot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// 三角网支撑的仿射维数。线网只含共线链，零维只含单点。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MeshDimension { Empty, Point, Line, Area }

/// 构网原始操作计数。删除槽保留在同一 arena 并可立即回收。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TriangulationCost {
    pub edge_creations: u64,
    pub edge_removals: u64,
    pub edge_slots: u64,
    pub corridor_faces: u64,
    pub recovery_attempts: u64,
    pub recovery_flips: u64,
    pub lawson_attempts: u64,
    pub lawson_flips: u64,
}

/// 候选的两个面按边方向分成左侧和右侧，无界侧为 NONE。
#[derive(Clone, Copy)]
pub struct CandidateEdge {
    pub vertices: [u32; 2],
    pub faces: [u32; 2],
    pub source: u32,
    pub material_left: bool,
}

/// 边号 i 对应顶点 i 到 (i+1)%3。材料为候选事实，须由独立检查验证。
#[derive(Clone, Copy)]
pub struct CandidateTriangle {
    pub vertices: [u32; 3],
    pub edges: [u32; 3],
    pub material: bool,
}

pub struct Candidate<'l> {
    pub dimension: MeshDimension,
    pub points: BudgetedScratch<'l, Point>,
    pub edges: BudgetedScratch<'l, CandidateEdge>,
    pub triangles: BudgetedScratch<'l, CandidateTriangle>,
    pub cost: TriangulationCost,
}

/// @brief 从已发布有序 P0 点集构造无约束候选，共圆内边由分治的确定规则选取。
/// @pre ledger 计入整个借用点集和本调用控制，几何存储全部在该 ledger 下申请。
/// @complexity N 为站点数。线性扫描退化，平面分治 O(N log N)，全部存储 O(N)。
pub fn delaunay<'l>(ledger: &'l ResourceLedger, points: &PointSet, cancel: CancellationToken<'_>) -> Result<Candidate<'l>> {
    observe(cancel)?;
    let mut sites = BudgetedScratch::try_allocate(ledger, usize::try_from(points.len()).map_err(|_| capacity())?)?;
    for point in points.iter() {
        observe(cancel)?;
        sites.push(point)?;
    }
    let dimension = dimension(sites.as_slice(), cancel)?;
    let n = sites.as_slice().len();
    if dimension != MeshDimension::Area {
        let count = n.saturating_sub(1);
        let mut edges = BudgetedScratch::try_allocate(ledger, count)?;
        for a in 0..count {
            observe(cancel)?;
            edges.push(CandidateEdge { vertices: [a as u32, (a + 1) as u32], faces: [NONE; 2], source: NONE, material_left: false })?;
        }
        return Ok(Candidate { dimension, points: sites, edges, triangles: BudgetedScratch::try_allocate(ledger, 0)?, cost: TriangulationCost::default() });
    }
    let mut arena = Arena::new(ledger, n)?;
    let (_, outer) = divide::build(&mut arena, sites.as_slice(), 0, n as u32, cancel)?;
    snapshot::export(ledger, sites, &arena, outer, TriangulationCost::default(), cancel)
}

pub(super) fn dimension(points: &[Point], cancel: CancellationToken<'_>) -> Result<MeshDimension> {
    let n = points.len();
    if n >= NONE as usize { return Err(capacity()); }
    if n < 2 { return Ok(if n == 0 { MeshDimension::Empty } else { MeshDimension::Point }); }
    for &p in &points[1..n-1] {
        observe(cancel)?;
        if orientation(points[0], points[n-1], p) != 0 { return Ok(MeshDimension::Area); }
    }
    Ok(MeshDimension::Line)
}

pub fn control_bytes() -> u64 {
    // 分治每层至少折半，quad-edge 域将深度压至 32 以内。固定栏为每个活动层保留值槽。
    let frame = size_of::<([u32; 26], [usize; 10], [i128; 5], [CancellationToken<'_>; 3], [Result<(u32, u32)>; 3], [&[Point]; 4])>();
    (32 * frame + size_of::<([Candidate<'_>; 4], [Arena<'_>; 4], [BudgetedScratch<'_, u32>; 16], [usize; 48], [CandidateEdge; 10], [CandidateTriangle; 10])>()) as u64
        + crate::cdt::control_bytes()
}
