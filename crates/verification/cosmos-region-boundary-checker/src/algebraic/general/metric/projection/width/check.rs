//! 直接读取原始行和相邻开间，逆序核实正宽度、最早位置、全部并列及物理判限。
use super::{ProjectionMinimum, ProjectionWidthKind as Kind, input::Input, super::{
    scalar::import, super::{Arena,Scalar},
}};
use crate::{RegionCoordinate,error::{capacity_error,observe,rejected,require}};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::QuadraticBranch;

/// 原二次值为中心加带符号的根。直接读取已核普通记录，不走转写和选行路径。
fn quadratic(w: &mut Arena<'_, '_>, value: RegionCoordinate<'_>) -> Result<Scalar> {
    let center = w.rational(value.center().into())?;
    let Some((branch,b)) = value.radical() else { return Ok(Scalar([center,1])); };
    let q = w.rational(b.into())?;
    let root = w.sqrt(q)?;
    let term = match branch {
        QuadraticBranch::Negative => w.sub(0,root)?,
        QuadraticBranch::Positive => root,
    };
    Ok(Scalar([w.add(center,term)?,1]))
}

fn count(input: Input<'_>, kind: Kind) -> usize {
    match (input,kind) {
        (Input::Ordinary(p),Kind::Occupied) => p.interval_count(),
        (Input::Ordinary(p),Kind::InternalGap) => p.gap_count(),
        (Input::Algebraic(p),Kind::Occupied) => p.interval_count(),
        (Input::Algebraic(p),Kind::InternalGap) => p.gap_count(),
    }
}

/// 按真实参数验证单点标志。间隙从原有 gap 入口读取，不复用生成方的前项缓存。
fn read(
    w: &mut Arena<'_, '_>, input: Input<'_>, kind: Kind, i: usize,
) -> Result<Option<[Scalar;2]>> {
    let (a,b,single) = match (input,kind) {
        (Input::Ordinary(p),Kind::Occupied) => {
            let row = p.interval(i).ok_or_else(rejected)?;
            (quadratic(w,row.start)?,quadratic(w,row.end)?,row.is_point)
        }
        (Input::Ordinary(p),Kind::InternalGap) => {
            let gap = p.gap(i).ok_or_else(rejected)?;
            (quadratic(w,gap.start)?,quadratic(w,gap.end)?,false)
        }
        (Input::Algebraic(p),Kind::Occupied) => {
            let row = p.interval(i).ok_or_else(rejected)?;
            (import(w,row.start.data)?,import(w,row.end.data)?,row.is_point)
        }
        (Input::Algebraic(p),Kind::InternalGap) => {
            let gap = p.gap(i).ok_or_else(rejected)?;
            (import(w,gap.start.data)?,import(w,gap.end.data)?,false)
        }
    };
    require(a.compare(w,b)? == if single { Equal } else { Less })?;
    Ok((!single).then_some([a,b]))
}

/// 对非负宽度和非负限值，平方保持次序。先构造精确限值，再平方，不在 u64 内相乘。
fn physical(
    w: &mut Arena<'_, '_>, input: Input<'_>, [a,b]: [Scalar;2], limit_nm: u64,
) -> Result<Ordering> {
    let direction: [RationalInputLimbs<'_>;2] = match input {
        Input::Ordinary(p) => p.frame()?.direction.map(Into::into),
        Input::Algebraic(p) => p.frame()?.direction.map(|v|v.0),
    };
    let mut sum = Scalar::ZERO;
    for axis in direction {
        let d = Scalar([w.rational(axis)?,1]);
        let (left,right) = (a.mul(w,d)?,b.mul(w,d)?);
        let square = right.sub(w,left)?.square(w)?;
        sum = sum.add(w,square)?;
    }
    let bound = Scalar::integer(w,i128::from(limit_nm))?.square(w)?;
    sum.compare(w,bound)
}

/// @brief 候选 [a,b] 不宽于 [c,d] 当且仅当 b+c≤d+a。逆序覆盖所有原始位置。
/// @post 逐一排除遗漏的更小值和更早同宽者，核同宽总数，空结论也须查完。
/// @complexity O(N+1) 次精确运算，工作区仅保留候选与当前行，另计幅值和消元。
/// @thread_safety 只读原输入，独占核验区。失败不交付次序和下标。
pub(super) fn verify(
    w: &mut Arena<'_, '_>, input: Input<'_>, kind: Kind, limit_nm: u64, hit: Option<ProjectionMinimum>,
) -> Result<()> {
    let n = count(input,kind);
    let selected = if let Some(item) = hit {
        require(item.first_index<n && item.tie_count>0 && item.tie_count<=n)?;
        let pair = read(w,input,kind,item.first_index)?.ok_or_else(rejected)?;
        let base = w.mark();
        require(physical(w,input,pair,limit_nm)? == item.order)?;
        w.trim(base);
        Some(pair)
    } else { None };
    let base = w.mark();
    let mut first = None;
    let mut ties = 0usize;
    for i in (0..n).rev() {
        observe(w.cancel)?;
        if let Some([c,d]) = read(w,input,kind,i)? {
            let [a,b] = selected.ok_or_else(rejected)?;
            let (x,y) = (b.add(w,c)?,d.add(w,a)?);
            match x.compare(w,y)? {
                Greater => return Err(rejected()),
                Equal => {
                    ties = ties.checked_add(1).ok_or_else(capacity_error)?;
                    first = Some(i);
                }
                Less => {}
            }
        }
        w.trim(base);
    }
    require(first == hit.map(|v|v.first_index) && ties == hit.map_or(0,|v|v.tie_count))
}
