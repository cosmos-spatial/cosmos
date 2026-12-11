use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_numeric::{IntegerSign::{Negative, Positive, Zero}, dyadic::{DyadicContext, DyadicInterval}};

use super::geometry::{Vector, determinant, dot};

/// 每一工作精度只保留一个 π 区间。首次遇弧后才初始化，纯直段及空源不计算 π。
pub(super) struct Angles<'l>(Option<DyadicInterval<'l>>);

impl<'l> Angles<'l> {
    pub(super) fn new() -> Self { Self(None) }

    pub(super) fn pi(&mut self, ctx: &DyadicContext<'l, '_>) -> Result<&DyadicInterval<'l>> {
        if self.0.is_none() { self.0 = Some(ctx.pi()?); }
        Ok(self.0.as_ref().expect("当前轮次已初始化 π"))
    }

    /// @brief 包围沿发布方向从 v 到 w 的正扫角，弧度无量纲。
    /// @pre 端点是同一正半径圆上两个相异真点，v、w 和 ρ 由同一冻结边建立。
    /// @post 叉积和点积的符号区间只排除数学上不可能的分支。尚未分离时保留全部分支。
    /// @note d=0 时相异同圆端点必然对拓，c=0 时短扫角为 π/2。接近同向时仍
    /// 区分近零与近 2π。未获严格正的 ρ 下界时先使用 [0,2π]，总区间驱动细化。
    /// @complexity 外围为常数次区间操作。反正切耗时 O(p³)，p 为当前二进小数位数。
    pub(super) fn sweep(
        &mut self, ctx: &DyadicContext<'l, '_>, v: &Vector<'l>, w: &Vector<'l>,
        rho: &DyadicInterval<'l>, direction: ArcDirection,
    ) -> Result<DyadicInterval<'l>> {
        let pi = self.pi(ctx)?;
        let c = dot(ctx, v, w)?;
        let d = determinant(ctx, v, w)?;
        let d = if matches!(direction, ArcDirection::Clockwise) { ctx.negate(d)? } else { d };
        if matches!((d.lower().0, d.upper().0), (Zero, Zero)) { return ctx.copy(pi); }
        let turn = ctx.scale_unsigned(pi, 2)?;
        if !matches!(rho.lower().0, Positive) { return ctx.hull(ctx.zero(), turn); }

        let short = match (c.lower().0, c.upper().0) {
            (Zero, Zero) => ctx.half(pi)?,
            (lo, hi) => {
                let q = folded(ctx, c, &d, rho)?;
                match (lo, hi) {
                    (Positive | Zero, _) => q,
                    (_, Negative | Zero) => ctx.sub(pi, &q)?,
                    _ => ctx.hull(ctx.sub(pi, &q)?, q)?,
                }
            }
        };
        let short = ctx.intersect_nonnegative(short, Some(pi))?;
        let sweep = match (d.lower().0, d.upper().0) {
            (Positive | Zero, _) => short,
            (_, Negative | Zero) => ctx.sub(&turn, &short)?,
            _ => ctx.hull(ctx.sub(&turn, &short)?, short)?,
        };
        ctx.intersect_nonnegative(sweep, Some(&turn))
    }
}

/// 第一象限折合角 β。令 c=ρcos(α)、d=ρsin(α)，
/// u=|d|/(ρ+|c|)=tan(β/2)，t=u/(1+sqrt(1+u²))=tan(β/4)。
/// β≤π/2 给出 t≤sqrt(2)−1<1/2，故即使输入界较宽仍能交入快速收敛域。
fn folded<'l>(
    ctx: &DyadicContext<'l, '_>, c: DyadicInterval<'l>, d: &DyadicInterval<'l>, rho: &DyadicInterval<'l>,
) -> Result<DyadicInterval<'l>> {
    let one = ctx.unsigned(1)?;
    let u = ctx.div_positive(&ctx.abs(ctx.copy(d)?)?, &ctx.add(rho, &ctx.abs(c)?)?)?;
    let u = ctx.intersect_nonnegative(u, Some(&one))?;
    let t = ctx.div_positive(&u, &ctx.add(&one, &ctx.sqrt(&ctx.add(&one, &ctx.square(&u)?)?)?)?)?;
    let t = ctx.intersect_nonnegative(t, Some(&ctx.half(&one)?))?;
    ctx.scale_unsigned(&ctx.atan_small(&t)?, 4)
}
