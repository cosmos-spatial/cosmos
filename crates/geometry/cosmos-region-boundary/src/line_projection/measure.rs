//! 代数参数集的正向占用长度。各有向区间均属于同一个工作格与资源账。
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, dyadic::{DyadicContext, DyadicInterval}};

type Pair<'l> = [DyadicInterval<'l>;2];

/// 真实分母严格正。上界非正与前件矛盾，下界未分离只能整轮细化。
fn separated(value: &DyadicInterval<'_>) -> Result<bool> {
    if !matches!(value.upper().0,IntegerSign::Positive) {
        return Err(Error::new(ErrorCode::CandidateRejected));
    }
    Ok(matches!(value.lower().0,IntegerSign::Positive))
}

/// 真实行满足 a/ad≤b/bd。两分母已分离时，向下舍入后的乘积仍可能为零。
fn width<'l>(
    ctx: &DyadicContext<'l,'_>, [a,ad]: Pair<'l>, [b,bd]: Pair<'l>,
) -> Result<Option<DyadicInterval<'l>>> {
    let (left,right) = (separated(&ad)?,separated(&bd)?);
    if !left || !right { return Ok(None); }
    let divisor = ctx.mul(&ad,&bd)?;
    if !separated(&divisor)? { return Ok(None); }
    let diff = ctx.sub(&ctx.mul(&b,&ad)?,&ctx.mul(&a,&bd)?)?;
    let span = ctx.intersect_nonnegative(diff,None)?;
    Ok(Some(ctx.div_positive(&span,&divisor)?))
}

/// @brief 按已发布的严格分离区间正向累加参数宽度，再乘方向模。
/// @pre read 按号借读两端与单点标志。terms 交付本格上的分子、正分母包围，
/// direction 交付同格两轴分量。所有幅值与取消状态属于同一调用。
/// @post 只含单点或无行时精确为零。分母未分离时返回 None，错误和取消原样返回。
/// @complexity N 行、S 个使用的局部节点，一轮 O(N+S) 次区间运算，另计位长和暂存。
/// @thread_safety 同步独占工作区，按原次序借读并回收各行，不能跨轮复用未分离的值。
pub fn occupied_length<'l,T>(
    ctx: &DyadicContext<'l,'_>, n: usize, cancel: CancellationToken<'_>,
    mut read: impl FnMut(usize) -> Result<([T;2],bool)>,
    mut terms: impl FnMut(T) -> Result<Pair<'l>>,
    direction: impl FnOnce() -> Result<Pair<'l>>,
) -> Result<Option<DyadicInterval<'l>>> {
    let mut sum = ctx.zero();
    let mut positive = false;
    for i in 0..n {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let ([start,end],single) = read(i)?;
        if single { continue; }
        let (a,b) = (terms(start)?,terms(end)?);
        let Some(span) = width(ctx,a,b)? else { return Ok(None); };
        positive = true;
        sum = ctx.add(&sum,&span)?;
    }
    if positive {
        let [x,y] = direction()?;
        let norm = ctx.sqrt(&ctx.add(&ctx.square(&x)?,&ctx.square(&y)?)?)?;
        sum = ctx.mul(&sum,&norm)?;
    }
    Ok(Some(sum))
}
