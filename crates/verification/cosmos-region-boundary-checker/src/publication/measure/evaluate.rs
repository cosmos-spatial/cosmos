use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, FragmentInputLimbs};
use cosmos_numeric::dyadic::{DyadicContext, DyadicInterval};

use super::{angle::Angles, geometry::{self, Vector}, source::{Source, full_circle}};
use crate::error::{capacity_error, observe, rejected, require};

/// 证据与一个具体发布源、请求精度和本轮工作格绑定。所有参与项仅从该源读取。
pub(super) struct Certificate<'s, 'l> {
    pub(super) source: Source<'s>,
    pub(super) requested: u32,
    pub(super) fraction_bits: u64,
    pub(super) area: Option<DyadicInterval<'l>>,
    pub(super) length: DyadicInterval<'l>,
    pub(super) circle_walks: usize,
}

impl Certificate<'_, '_> {
    pub(super) fn satisfies(&self, ctx: &DyadicContext<'_, '_>) -> Result<bool> {
        if let Some(area) = &self.area {
            if !ctx.within_width(area, u64::from(self.requested))? { return Ok(false); }
        }
        ctx.within_width(&self.length, u64::from(self.requested))
    }
}

/// @brief 对同一次冻结源直接构造 Green 面积及解析长度区间。
/// @pre Region 的闭游走沿材料在左，游走成员是不交叠的完整已检边划分。
/// WireSet 已归并重合开边，普通交接触曲段已逐原子核对无重叠。共享端点不贡献长度。
/// 已核闭投影按实际占用计量，逐区间另由两轴位移复核。
/// @post 每个实际边、互补弧对或入选经过各计一次。代数分母未分离时返回 None。
/// 有向经过按请求行逐一读取，另付每行二分查找的代价。
/// @complexity E 条边，C 个整圆游走，O(E) 次固定精度几何项，至多 E−2C 次
/// 普通弧反正切，作用在实际幅值与本轮工作位数上。代数投影另按每端点可达节点数线性求值。
/// @thread_safety 冻结输入独立只读，本调用独占账目与数值暂存。
pub(super) fn evaluate<'s, 'l>(
    source: Source<'s>, requested: u32, ctx: &DyadicContext<'l, '_>,
    ledger: &'l cosmos_runtime::ResourceLedger, consolidate_circles: bool, cancel: CancellationToken<'_>,
) -> Result<Option<Certificate<'s, 'l>>> {
    let mut angles = Angles::new();
    let mut length = ctx.zero();
    let mut circle_walks = 0;
    let area = match source {
        Source::Algebraic(_) | Source::Curves(_) | Source::Visits(_) | Source::Run(_) => {
            return super::algebraic::evaluate(source, requested, ctx, cancel);
        }
        Source::AlgebraicProjection(image) => {
            let Some(total) = super::algebraic_projection::length(image,ctx,ledger,cancel)? else {
                return Ok(None);
            };
            length = total;
            None
        }
        Source::Projection(image) => {
            length = super::projection::length(image, ctx, cancel)?;
            None
        }
        Source::Wire(_) | Source::Contacts(_) => {
            for id in 0..source.edge_count() {
                let input = match source {
                    Source::Wire(wire) => wire.edge_input(id, cancel)?,
                    Source::Contacts(curves) => curves.edge_input(id, cancel)?,
                    _ => return Err(rejected()),
                };
                let (_, piece) = integrate(ctx, &mut angles, input, None)?;
                length = ctx.add(&length, &piece)?;
            }
            None
        }
        Source::Region(region) => {
            let mut twice_area = ctx.zero();
            let mut circles_area_factor = ctx.zero();
            let mut circles_length_factor = ctx.zero();
            let mut covered = 0usize;
            for id in 0..region.walk_count() {
                observe(cancel)?;
                let walk = region.walk(id).ok_or_else(rejected)?;
                if consolidate_circles {
                    if let Some((rho, direction)) = full_circle(region, id, &walk, cancel)? {
                        let r = geometry::positive_root(ctx, rho)?;
                        let rho = geometry::rational(ctx, rho)?;
                        let signed = if matches!(direction, ArcDirection::Clockwise) { ctx.negate(rho)? } else { rho };
                        circles_area_factor = ctx.add(&circles_area_factor, &signed)?;
                        circles_length_factor = ctx.add(&circles_length_factor, &r)?;
                        covered = covered.checked_add(2).ok_or_else(capacity_error)?;
                        circle_walks += 1;
                        continue;
                    }
                }

                // 任意同一有理锚点的平移项沿闭游走相消。用首边起点的有理部分减少幅值。
                let first = region.edge_input(walk.edge(0).ok_or_else(rejected)?, cancel)?;
                let anchor = geometry::rational_point(ctx, first.endpoints[0].map(|q| q.center))?;
                for edge in walk.edges() {
                    let input = region.edge_input(edge, cancel)?;
                    let (piece_area, piece_length) = integrate(ctx, &mut angles, input, Some(&anchor))?;
                    twice_area = ctx.add(&twice_area, &piece_area)?;
                    length = ctx.add(&length, &piece_length)?;
                    covered = covered.checked_add(1).ok_or_else(capacity_error)?;
                }
            }
            require(covered == region.edge_count())?;
            let mut area = ctx.half(&twice_area)?;
            if circle_walks != 0 {
                let pi = angles.pi(ctx)?;
                area = ctx.add(&area, &ctx.mul(pi, &circles_area_factor)?)?;
                let all_circumferences = ctx.mul(&ctx.scale_unsigned(pi, 2)?, &circles_length_factor)?;
                length = ctx.add(&length, &all_circumferences)?;
            }
            Some(ctx.intersect_nonnegative(area, None)?)
        }
    };
    let length = ctx.intersect_nonnegative(length, None)?;
    Ok(Some(Certificate { source, requested, fraction_bits: ctx.fraction_bits(), area, length, circle_walks }))
}

/// Green 积分贡献是相对锚点的二倍有向面积和同一条边的无向长度。
/// 直边为 det(S−O,T−O)，弧为 det(C−O,T−S)+ρ·θ。θ 的符号跟发布方向。
/// WireSet 不构造面积贡献，也不做面或游走准备。
fn integrate<'l>(
    ctx: &DyadicContext<'l, '_>, angles: &mut Angles<'l>, edge: FragmentInputLimbs<'_>, anchor: Option<&Vector<'l>>,
) -> Result<(DyadicInterval<'l>, DyadicInterval<'l>)> {
    let [s, t] = edge.endpoints;
    let s = geometry::point(ctx, s)?;
    let t = geometry::point(ctx, t)?;
    let delta = geometry::difference(ctx, &t, &s)?;
    let Some(direction) = edge.arc_direction else {
        return segment(ctx, &s, &t, &delta, anchor);
    };

    let [h, k, rho] = edge.coefficients;
    let center = geometry::rational_point(ctx, [h, k])?;
    let squared_radius = geometry::rational(ctx, rho)?;
    let r = geometry::positive_root(ctx, rho)?;
    arc(ctx, angles, [&s, &t], &delta, &center, &squared_radius, &r, direction, anchor)
}

pub(super) fn segment<'l>(
    ctx: &DyadicContext<'l, '_>, s: &Vector<'l>, t: &Vector<'l>, delta: &Vector<'l>, anchor: Option<&Vector<'l>>,
) -> Result<(DyadicInterval<'l>, DyadicInterval<'l>)> {
    let area = if let Some(o) = anchor {
        geometry::determinant(ctx, &geometry::difference(ctx, s, o)?, &geometry::difference(ctx, t, o)?)?
    } else { ctx.zero() };
    Ok((area, geometry::norm(ctx, delta)?))
}

pub(super) fn arc<'l>(
    ctx: &DyadicContext<'l, '_>, angles: &mut Angles<'l>, [s, t]: [&Vector<'l>; 2], delta: &Vector<'l>,
    center: &Vector<'l>, squared_radius: &DyadicInterval<'l>, r: &DyadicInterval<'l>,
    direction: ArcDirection, anchor: Option<&Vector<'l>>,
) -> Result<(DyadicInterval<'l>, DyadicInterval<'l>)> {
    let theta = angles.sweep(ctx, &geometry::difference(ctx, s, center)?,
        &geometry::difference(ctx, t, center)?, squared_radius, direction)?;
    let length = ctx.mul(r, &theta)?;
    let area = if let Some(o) = anchor {
        let arc = ctx.mul(squared_radius, &theta)?;
        let arc = if matches!(direction, ArcDirection::Clockwise) { ctx.negate(arc)? } else { arc };
        let displacement = geometry::determinant(ctx, &geometry::difference(ctx, center, o)?, delta)?;
        ctx.add(&displacement, &arc)?
    } else { ctx.zero() };
    Ok((area, length))
}
