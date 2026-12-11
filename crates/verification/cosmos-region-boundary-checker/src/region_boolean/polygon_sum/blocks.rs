use super::{Vertex, control::shape_mismatch, original};
use crate::error::{cancel_at, capacity_error, observe};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_triangulation_checker::{AccountedMaterialMesh, CdtInput, accounted_material_mesh};

pub(super) enum Blocks<'l> {
    Empty,
    Convex(BudgetedScratch<'l, Vertex>),
    Mesh(AccountedMaterialMesh<'l>),
}

impl Blocks<'_> {
    pub(super) fn size(&self) -> Result<[usize; 2]> {
        Ok(match self {
            Self::Empty => [0, 0],
            Self::Convex(points) => [1, points.as_slice().len()],
            Self::Mesh(mesh) => {
                let count = mesh.material_count();
                [count, count.checked_mul(3).ok_or_else(capacity_error)?]
            }
        })
    }

    pub(super) fn visit(
        &self,
        cancel: CancellationToken<'_>,
        mut consume: impl FnMut(&[Vertex]) -> Result<()>,
    ) -> Result<()> {
        match self {
            Self::Empty => Ok(()),
            Self::Convex(points) => consume(points.as_slice()),
            Self::Mesh(mesh) => {
                for triangle in mesh.triangles() {
                    observe(cancel)?;
                    if let Some(points) = triangle {
                        consume(&points.map(vertex))?;
                    }
                }
                Ok(())
            }
        }
    }
}

pub(super) fn extent(ring: &[Point], cancel: CancellationToken<'_>) -> Result<Vertex> {
    let mut lo = vertex(*ring.first().ok_or_else(shape_mismatch)?);
    let mut hi = lo;
    for &point in ring {
        observe(cancel)?;
        let p = vertex(point);
        for axis in 0..2 {
            lo[axis] = lo[axis].min(p[axis]);
            hi[axis] = hi[axis].max(p[axis]);
        }
    }
    Ok(delta(lo, hi))
}

/// 原孔在过滤生效前先按完整输入取得严资格。未过滤时原 CDT 自己核对全部孔。
pub(super) fn certify<'l>(
    input: Option<CdtInput<'_>>,
    count: usize,
    other: Option<Vertex>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Blocks<'l>> {
    let Some(input) = input else {
        return Ok(Blocks::Empty);
    };
    let at_input = cancel_at(ErrorStage::InputValidation);
    let mut removed = 0;
    let mut retain = BudgetedScratch::try_allocate(ledger, input.holes.len())?;
    let mut retained_count = input.outer.len();
    for &hole in input.holes {
        observe(cancel).map_err(at_input)?;
        let eligible = if let Some(other) = other {
            let hole_extent = extent(hole, cancel).map_err(at_input)?;
            other[0] >= hole_extent[0] || other[1] >= hole_extent[1]
        } else {
            false
        };
        if eligible {
            removed += 1;
        } else {
            retain.push(hole)?;
            retained_count = retained_count
                .checked_add(hole.len())
                .ok_or_else(capacity_error)?;
        }
    }
    if removed != 0 {
        original::verify(input, count, ledger, cancel, || {})?;
    }
    let retained = CdtInput {
        outer: input.outer,
        holes: retain.as_slice(),
    };
    if retained.holes.is_empty() {
        if let Some(outline) = convex_block(retained.outer, ledger, cancel).map_err(at_input)? {
            return Ok(Blocks::Convex(outline));
        }
    }
    accounted_material_mesh(retained, retained_count, ledger, cancel).map(Blocks::Mesh)
}

/// @brief 两条严格字典序单调链与同向转角证明一个正面积简单凸环。
/// @note 跳过同向零转角，保留原环几何。无法取得凸证时交通用原环检查。
fn convex_block<'l>(
    ring: &[Point],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Option<BudgetedScratch<'l, Vertex>>> {
    let mut ends = [0, 0];
    let mut area = 0;
    for (i, &p) in ring.iter().enumerate() {
        observe(cancel)?;
        if vertex(p) < vertex(ring[ends[0]]) {
            ends[0] = i;
        }
        if vertex(p) > vertex(ring[ends[1]]) {
            ends[1] = i;
        }
        area += cross(vertex(p), vertex(ring[(i + 1) % ring.len()]));
    }
    if area == 0 {
        return Ok(None);
    }
    let n = ring.len();
    let step = if area > 0 { 1 } else { n - 1 };
    let mut turns = 0;
    let mut rising = true;
    let mut i = ends[0];
    for _ in ring {
        observe(cancel)?;
        if i == ends[1] {
            rising = false;
        }
        let triple = [(i + n - step) % n, i, (i + step) % n].map(|j| vertex(ring[j]));
        let [a, b, c] = triple;
        let turn = cross(delta(a, b), delta(b, c));
        if (rising && b >= c) || (!rising && b <= c) || turn < 0 || (turn == 0 && ends.contains(&i))
        {
            return Ok(None);
        }
        turns += usize::from(turn != 0);
        i = (i + step) % n;
    }
    if turns < 3 {
        return Ok(None);
    }
    let mut result = BudgetedScratch::try_allocate(ledger, turns)?;
    let mut i = ends[0];
    for _ in ring {
        observe(cancel)?;
        let [a, b, c] = [(i + n - step) % n, i, (i + step) % n].map(|j| vertex(ring[j]));
        if cross(delta(a, b), delta(b, c)) > 0 {
            result.push(b)?;
        }
        i = (i + step) % n;
    }
    Ok(Some(result))
}

pub(super) fn vertex(point: Point) -> Vertex {
    [i64::from(point.x()), i64::from(point.y())]
}
pub(super) fn delta(a: Vertex, b: Vertex) -> Vertex {
    [b[0] - a[0], b[1] - a[1]]
}
pub(super) fn cross(a: Vertex, b: Vertex) -> i128 {
    i128::from(a[0]) * i128::from(b[1]) - i128::from(a[1]) * i128::from(b[0])
}
