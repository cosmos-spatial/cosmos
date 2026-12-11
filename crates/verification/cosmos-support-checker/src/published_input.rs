//! 已发布数值的同步投影。此处仅安全重借精确数，不签发来源或发布资格。

use crate::error::{observe, overflow, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArcDirection, PointInput, PrimitiveFragment, QuadraticInputLimbs, RationalCircleInput,
    RationalInputLimbs, RationalLineInput,
};
use cosmos_numeric::{QuadraticRef, RationalRef};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

mod numbers;
use numbers::{Coordinate, Numbers};

/// 发布边的载体、方向及在同一发布对象内解释的端点号。
pub struct ProjectionEdge<'a> {
    pub coefficients: [RationalInputLimbs<'a>; 3],
    pub endpoints: [usize; 2],
    pub direction: Option<ArcDirection>,
}

/// 对不可变点目录和选定边次序的同步读取接口。实现者负责将目录绑定到真实输入角色。
/// 每个边端使用本源稳定点号。跨 crate 调用仍按受检入口构造有理与二次数。
pub trait PublishedGeometryProjection {
    fn point_count(&self) -> usize;
    fn edge_count(&self) -> usize;
    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]>;
    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>,
        visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()>;
}

struct Edge<'a> {
    coefficients: [RationalRef<'a, 'a>; 3],
    endpoints: [usize; 2],
    direction: Option<ArcDirection>,
}

impl<'a> Edge<'a> {
    fn fragment<'v>(&'v self, points: &'v [[QuadraticRef<'v, 'a, 'a>; 2]]) -> PrimitiveFragment<'v, 'a, 'a> {
        let [a, b, c] = &self.coefficients;
        let endpoints = self.endpoints.map(|id| {
            let [x, y] = &points[id];
            PointInput { x, y }
        });
        match self.direction {
            None => PrimitiveFragment::Segment { line: RationalLineInput { a, b, c }, endpoints },
            Some(direction) => PrimitiveFragment::Arc {
                circle: RationalCircleInput { h: a, k: b, radius_squared: c }, endpoints, direction,
            },
        }
    }
}

/// @brief 按输入角色和边次序建立闭片段所需的精确只读视图。
/// @pre 每份输入的边端使用自身点号。账目已经登记全部源借用和固定控制。
/// @post 每个稳定点的有理分量及根分类读取一次，边载体各重借一次。消费函数仅见同批片段。
/// @complexity R 为源数，P 为稳定点数，N 为边数，L 为最大有理分量位长。
/// O(R+(P+N)L³) 时间，O(P+N) 个描述槽和 O(L) 位独占幅值。逐源观察取消，包含空源。
/// @thread_safety 调用内独占暂存，精确视图不能由消费函数带出。取消及预算错误直接返回。
pub fn with_projected_fragments<T>(
    sources: &[impl PublishedGeometryProjection],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[PrimitiveFragment<'_, '_, '_>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    observe(cancel)?;
    let [point_count, edge_count] = sources.iter().try_fold([0usize; 2], |[points, edges], input| {
        observe(cancel)?;
        Ok([points.checked_add(input.point_count()).ok_or_else(overflow)?,
            edges.checked_add(input.edge_count()).ok_or_else(overflow)?])
    })?;
    let mut numbers = Numbers::new(ledger, cancel);
    let mut points = BudgetedScratch::try_allocate(ledger, point_count)?;
    let mut edges = BudgetedScratch::try_allocate(ledger, edge_count)?;
    for input in sources {
        observe(cancel)?;
        let base = points.as_slice().len();
        let first_edge = edges.as_slice().len();
        let point_limit = input.point_count();
        for point in 0..point_limit {
            observe(cancel)?;
            let [x, y] = input.point_limbs(point, cancel)?;
            points.push([numbers.coordinate(x)?, numbers.coordinate(y)?])?;
        }
        input.visit_edges(cancel, |ProjectionEdge { coefficients, endpoints, direction }| {
            observe(cancel)?;
            let [start, end] = endpoints;
            require(start < point_limit && end < point_limit)?;
            let [a, b, c] = coefficients;
            let coefficients = [numbers.carrier(a)?, numbers.carrier(b)?, numbers.carrier(c)?];
            edges.push(Edge { coefficients, endpoints: [base + start, base + end], direction })
        })?;
        require(edges.as_slice().len() - first_edge == input.edge_count())?;
    }
    let mut views = BudgetedScratch::try_allocate(ledger, point_count)?;
    for [x, y] in points.as_slice() {
        observe(cancel)?;
        views.push([numbers.view(x)?, numbers.view(y)?])?;
    }
    let bits = numbers.bits();
    drop(numbers);

    // 现有排列接口借用连续 PrimitiveFragment。每个视图只引用相应的边载体和共用点表。
    let mut fragments = BudgetedScratch::try_allocate(ledger, edge_count)?;
    for edge in edges.as_slice() {
        observe(cancel)?;
        fragments.push(edge.fragment(views.as_slice()))?;
    }
    consume(fragments.as_slice(), bits)
}

/// 投影固定控制。点表、边表、片段及实际增长的幅值存储通过账目独立计量。
pub fn projection_control_bytes() -> usize {
    6 * size_of::<BudgetedScratch<'_, u64>>() + size_of::<(
        Numbers<'_, '_>, [Result<BudgetedScratch<'_, u32>>; 2],
        [Result<ProjectionEdge<'_>>; 2], [Result<[QuadraticInputLimbs<'_>; 2]>; 3],
        [Result<[Coordinate<'_>; 2]>; 2], [Result<[QuadraticRef<'_, '_, '_>; 2]>; 2],
        [Result<RationalRef<'_, '_>>; 8], [Result<cosmos_numeric::NaturalCapacity>; 5],
        [Option<(&[u32], &[u32])>; 8], [&mut [u32]; 5], [PrimitiveFragment<'_, '_, '_>; 2],
        [Result<usize>; 6], [usize; 18], [u64; 12], [Result<()>; 4], [CancellationToken<'_>; 5],
    )>()
}
