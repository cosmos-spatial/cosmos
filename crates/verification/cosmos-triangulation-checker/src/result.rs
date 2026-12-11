use crate::{capacity, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, SharedBuffer};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};
use cosmos_triangulation::{Candidate, MeshDimension, NONE, TriangulationCost};

const MATERIAL_LEFT: u64 = 1;
const SOURCE_REVERSED: u64 = 2;

/// 自持的已检精确三角网。位置、边号、面号均可按值读取。
pub struct Triangulation {
    words: SharedBuffer<u64>,
    layout: Layout,
    cost: TriangulationCost,
}

/// 原输入约束的环号与边号。环 0 是外环，后续为输入孔顺序。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriangleConstraint {
    pub ring: u32,
    pub edge: u32,
    pub material_left: bool,
}

/// `triangles` 随 `vertices` 的方向记左右两侧，外部面以 None 表示。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriangulationEdge {
    pub vertices: [u32; 2],
    pub triangles: [Option<u32>; 2],
    pub constraint: Option<TriangleConstraint>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriangleNeighbor { pub triangle: u32, pub side: u8 }

/// 顶点逆时针。第 i 侧从顶点 i 指向 i+1 (模 3)。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriangulationTriangle {
    pub vertices: [u32; 3],
    pub edges: [u32; 3],
    pub neighbors: [Option<TriangleNeighbor>; 3],
    pub material: bool,
}

#[derive(Clone, Copy)]
struct Layout { dimension: MeshDimension, sites: usize, edges: usize, triangles: usize, material: usize }

impl Triangulation {
    /// 冻结网格载荷及其实际共享控制大小。
    pub fn allocation_bytes(&self) -> u64 { self.words.allocation_bytes() }
    pub fn dimension(&self) -> MeshDimension { self.layout.dimension }
    pub fn point_count(&self) -> usize { self.layout.sites }
    pub fn edge_count(&self) -> usize { self.layout.edges }
    pub fn triangle_count(&self) -> usize { self.layout.triangles }
    pub fn material_triangle_count(&self) -> usize { self.layout.material }
    pub fn cost(&self) -> TriangulationCost { self.cost }

    pub fn point(&self, index: usize) -> Option<Point> {
        let [x, y] = split(*self.words.as_slice()[..self.layout.sites].get(index)?);
        Point::try_from_i32(RawPoint32::new(x as i32, y as i32)).ok()
    }

    pub fn edge(&self, index: usize) -> Option<TriangulationEdge> {
        if index >= self.layout.edges { return None; }
        let row = self.layout.sites + 4 * index;
        let words = self.words.as_slice();
        let [ring, edge] = split(words[row + 2]);
        Some(TriangulationEdge { vertices: split(words[row]), triangles: split(words[row + 1]).map(optional),
            constraint: (ring != NONE).then(|| TriangleConstraint { ring, edge, material_left: words[row + 3] & MATERIAL_LEFT != 0 }) })
    }

    /// 已核原环遍历相对当前规范边是否反向。无约束边及越界返回 None。
    pub fn edge_source_reversed(&self, index: usize) -> Option<bool> {
        if index >= self.layout.edges { return None; }
        let row = self.layout.sites + 4 * index;
        let words = self.words.as_slice();
        (split(words[row + 2])[0] != NONE).then(|| words[row + 3] & SOURCE_REVERSED != 0)
    }

    pub fn triangle(&self, index: usize) -> Option<TriangulationTriangle> {
        let (vertices, edges, material) = self.triangle_row(index)?;
        let neighbors = edges.map(|edge| {
            let [a, b] = self.edge(edge as usize)?.triangles;
            let neighbor = if a == Some(index as u32) { b } else { a }?;
            let (_, other_edges, _) = self.triangle_row(neighbor as usize)?;
            let side = other_edges.iter().position(|&other| other == edge)? as u8;
            Some(TriangleNeighbor { triangle: neighbor, side })
        });
        Some(TriangulationTriangle { vertices, edges, neighbors, material })
    }

    fn triangle_row(&self, index: usize) -> Option<([u32; 3], [u32; 3], bool)> {
        if index >= self.layout.triangles { return None; }
        let row = self.layout.sites + 4 * (self.layout.edges + index);
        let words = self.words.as_slice();
        let [a, b] = split(words[row]);
        let [c, d] = split(words[row + 1]);
        let [e, f] = split(words[row + 2]);
        Some(([a, b, c], [d, e, f], words[row + 3] != 0))
    }
}

pub(super) struct Prepared<'l> { words: PreparedResult<'l, u64>, layout: Layout, cost: TriangulationCost }

impl Prepared<'_> {
    pub(super) fn finish(self, cancel: CancellationToken<'_>) -> Result<Triangulation> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _)| error)?;
        Ok(Triangulation { words, layout: self.layout, cost: self.cost })
    }
}

/// 输入已核，冻结时逐原字段按位编码。一份载荷和其物理 owner 一起移交。
pub(super) fn prepare<'l>(
    ledger: &'l ResourceLedger, mesh: Candidate<'l>, constraint_ids: &[[u32; 3]], cancel: CancellationToken<'_>,
) -> Result<Prepared<'l>> {
    let points = mesh.points.as_slice();
    let edges = mesh.edges.as_slice();
    let triangles = mesh.triangles.as_slice();
    let count = edges.len().checked_add(triangles.len()).and_then(|n| n.checked_mul(4))
        .and_then(|n| n.checked_add(points.len())).ok_or_else(capacity)?;
    let mut out = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(count as u64)?)?;
    let mut loan = out.loan();
    for &point in points {
        observe(cancel)?;
        loan.append(pack([point.x() as u32, point.y() as u32]))?;
    }
    for edge in edges {
        observe(cancel)?;
        let [ring, local, reversed] = if edge.source == NONE { [NONE, NONE, 0] }
            else { constraint_ids[edge.source as usize] };
        let flags = MATERIAL_LEFT * u64::from(edge.material_left) | SOURCE_REVERSED * u64::from(reversed);
        for word in [pack(edge.vertices), pack(edge.faces), pack([ring, local]), flags] { loan.append(word)?; }
    }
    let mut material = 0;
    for t in triangles {
        observe(cancel)?;
        let [a, b, c] = t.vertices;
        let [d, e, f] = t.edges;
        for word in [pack([a,b]), pack([c,d]), pack([e,f]), u64::from(t.material)] { loan.append(word)?; }
        material += usize::from(t.material);
    }
    let layout = Layout { dimension: mesh.dimension, sites: points.len(), edges: edges.len(), triangles: triangles.len(), material };
    let cost = mesh.cost;
    let words = out.freeze(count).map_err(|(error, _)| error)?.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(Prepared { words, layout, cost })
}

fn optional(value: u32) -> Option<u32> { (value != NONE).then_some(value) }
fn pack([a,b]: [u32;2]) -> u64 { (u64::from(a) << 32) | u64::from(b) }
fn split(value: u64) -> [u32;2] { [(value >> 32) as u32, value as u32] }
