//! 解析边逐轴覆盖恒定的正交材料叠加。只构造未签发候选。

mod build;

use crate::{cross_profile::{BoundaryEdge, Curve, NumberedBoundary, NumberingWork, Vertex, number_by},
    storage::{invariant_error, observe}, window_clip::ClipRational as Q};
use cosmos_foundation::{CancellationToken, Result};

pub use build::{Candidate, candidate};

pub type Range = [Q; 2];
pub type Bounds = [Range; 2];
pub type Wall = (Q, bool);

/// 原边的精确安全区间。仅正交直线具有法向及沿法向从小到大的入材料方向。
#[derive(Clone, Copy)]
pub struct Extent {
    pub bounds: Bounds,
    pub wall: Option<(usize, bool)>,
}

/// 未认证的覆盖方向提示。Checker 须重读两表原边并证明此路由的完整覆盖。
#[derive(Clone, Copy)]
pub struct Route {
    pub band_input: usize,
    pub axis: usize,
}

fn include(window: &mut Option<Bounds>, bounds: Bounds) {
    *window = Some(match *window {
        None => bounds,
        Some([x, y]) => [[x[0].min(bounds[0][0]), x[1].max(bounds[0][1])],
            [y[0].min(bounds[1][0]), y[1].max(bounds[1][1])]],
    });
}

fn common([a, b]: [Option<Bounds>; 2]) -> Option<Bounds> {
    let [a, b] = [a?, b?];
    Some([overlap(a[0], b[0])?, overlap(a[1], b[1])?])
}

/// @brief 沿精确的有向截面恢复区域材料。调用方保证范围内没有转折和横截面的奇异点。
/// @pre walls 收录整个截面沿法向的全部交点，含公共盒以外的交点，第二字段表示进入材料。
/// @return 相同坐标或材料侧不交替时返回 false。只发出与 clip 有正长度交的区间。
/// @complexity W 为截面交点数，时间 O(W log(W+1))，原地排序。
fn clip_walls(
    walls: &mut [Wall], clip: Range, cancel: CancellationToken<'_>,
    mut emit: impl FnMut(Range) -> Result<()>,
) -> Result<bool> {
    cosmos_intersection::try_sort(walls, |a, b| {
        observe(cancel)?;
        Ok(a.0.cmp(&b.0))
    })?;
    clip_ordered_walls(walls.iter().copied(), clip, cancel, &mut emit)
}

/// 将已按墙坐标归并的完整截面配对，沿用 `clip_walls` 的有向覆盖条件。
fn clip_ordered_walls(
    mut walls: impl Iterator<Item = Wall>, clip: Range, cancel: CancellationToken<'_>,
    mut emit: impl FnMut(Range) -> Result<()>,
) -> Result<bool> {
    let mut previous = None;
    while let Some((lo, begin)) = walls.next() {
        observe(cancel)?;
        let Some((hi, end)) = walls.next() else { return Ok(false); };
        if !begin || end || lo >= hi || previous.is_some_and(|p| p >= lo) { return Ok(false); }
        previous = Some(hi);
        if let Some(range) = overlap([lo, hi], clip) { emit(range)?; }
    }
    Ok(true)
}

fn overlap(a: Range, b: Range) -> Option<Range> {
    let [lo, hi] = [a[0].max(b[0]), a[1].min(b[1])];
    (lo < hi).then_some([lo, hi])
}

/// @brief 按材料在左的方向发出矩形的四条最大有向线段，外部号为 0。
/// @pre 两轴区间均正长，调用方已确保坐标取负后仍可表示。
/// @complexity 定宽精确运算，固定时间和控制空间。
fn rectangle_edges([[l, r], [b, t]]: Bounds, material: usize) -> Option<[BoundaryEdge; 4]> {
    let unit = Q::new(1, 1)?;
    let neg = |a: Q| Q::ZERO.sub(a);
    let horizontal = |y| Some(Curve::Line([Q::ZERO, unit, neg(y)?]));
    let vertical = |x| Some(Curve::Line([unit, Q::ZERO, neg(x)?]));
    let vertex = |x, y| Vertex { x, axis: y, depth: Q::ZERO, side: 0 };
    let [p, q, s, w] = [vertex(l, b), vertex(r, b), vertex(r, t), vertex(l, t)];
    let edge = |a, b, curve| BoundaryEdge {
        vertices: [a, b], source: None, curve, clockwise: false, left: material, right: 0,
    };
    Some([edge(p, q, horizontal(b)?), edge(q, s, vertical(r)?),
        edge(s, w, horizontal(t)?), edge(w, p, vertical(l)?)])
}

/// @brief 依据精确整系数载体键组织正交结果的稳定编号。
/// @pre 输入是相互分离的矩形候选边，料侧编号稠密，每点恰有一入一出。
/// @post 依规范 01 编号。有理偏移的有符号系数按互素整数三元组排序。
/// @complexity E 条成品边，时间 O(E log(E+1))，额外独占槽 O(E)。
pub fn number<'a>(
    geometry: &'a mut [BoundaryEdge], interiors: usize, work: NumberingWork<'a>, cancel: CancellationToken<'_>,
) -> Result<NumberedBoundary<'a>> {
    let carrier = |edge: &BoundaryEdge| {
        let Curve::Line([a, b, c]) = edge.curve else { return Err(invariant_error()); };
        let [n, d] = c.parts();
        let [a, b] = [a.parts(), b.parts()];
        match (a, b) {
            ([0, 1], [1, 1]) => Ok([0, d, n]),
            ([1, 1], [0, 1]) => Ok([d, 0, n]),
            _ => Err(invariant_error()),
        }
    };
    number_by(geometry, [interiors, 0], work, cancel, |a, b| {
        Ok((carrier(a)?, a.vertices).cmp(&(carrier(b)?, b.vertices)))
    })
}
