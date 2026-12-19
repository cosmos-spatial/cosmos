//! 将真实源区间、排序和冻结字表绑定，逐项证明输出覆盖与可达。
use super::{
    candidate::{Span, Table}, result::Directory, scalar::compare, verify_edge,
    super::{AlgebraicDistanceSource as Source, Arena, Feature},
};
use crate::error::{observe,rejected,require};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::RationalInputLimbs;

fn same_words(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<bool> {
    if a.len()!=b.len() { return Ok(false); }
    for (x,y) in a.chunks(256).zip(b.chunks(256)) {
        observe(cancel)?;
        if x!=y { return Ok(false); }
    }
    Ok(true)
}

/// 两帧都已规范化。逐分量比较精确符号、分子与正分母，保留方向和尺度。
pub(super) fn same_frame(
    frame: [RationalInputLimbs<'_>;4], raw: super::AlgebraicProjectionFrameView<'_>, cancel: CancellationToken<'_>,
) -> Result<bool> {
    for (actual,input) in raw.origin.into_iter().chain(raw.direction).zip(frame) {
        if core::mem::discriminant(&actual.0.sign) != core::mem::discriminant(&input.sign)
            || !same_words(actual.0.numerator,input.numerator,cancel)?
            || !same_words(actual.0.denominator,input.denominator,cancel)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 按实际目录逐项检查全部记录。外部候选冻结前可能受损，必须在重放表达式之前完成。
/// 只读已核的局部字池或已发布端点。每个偏移同时限定前后两行。
pub(super) fn bind<'a,R>(
    frame: [RationalInputLimbs<'_>;4], out: &Directory<'_>, rows: &[R],
    read: impl Fn(&R) -> Result<[&'a [u32];2]>, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(out.len() == rows.len() && same_frame(frame,out.frame()?,cancel)?)?;
    for (i,row) in rows.iter().enumerate() {
        observe(cancel)?;
        for (actual,expected) in out.interval(i)?.into_iter().zip(read(row)?) {
            require(same_words(actual,expected,cancel)?)?;
        }
    }
    Ok(())
}

// 独立从实际各分项读取前缀边界。全程按源序核类型，避免点冒充边或只验到某个维度。
fn counts(source: Source<'_>) -> Result<(usize, usize, usize)> {
    let (area, curves, points) = match source {
        Source::Region(r) => (r.piece_count(),0,0),
        Source::OrdinaryIntersection(r,c,p) | Source::Inset(r,c,p) => (r.piece_count(),c.len(),p.len()),
        Source::WireIntersection(c,p) => (0,c.len(),p.len()),
        Source::Curves(c) => (0,c.len(),0),
        Source::IsolatedPoints(p) => (0,0,p.len()),
        Source::Point(_) => (0,0,1),
        Source::Segment(_) => (0,1,0),
        Source::Empty => (0,0,0),
        _ => return Err(rejected()),
    };
    let edges = area.checked_add(curves).ok_or_else(crate::error::capacity_error)?;
    let all = edges.checked_add(points).ok_or_else(crate::error::capacity_error)?;
    Ok((area,edges,all))
}

/// @brief 证明实际输出等于源片和孤点闭区间之并，返回核实的非点源片数。
/// @post 完整严格的 (左端真值, 片号) 次序与片数共同排除遗漏和重复。每个输出区间
/// 必须由不间断的源区间链从本身左端覆盖到右端，每片同时必须落在一个真实输出内。
/// @complexity N 个源片和点、U 行结果，O(N+U) 次精确谓词，按端点实际表达式和幅值计费。
/// @thread_safety 同步重借已发布材料与本次冻结候选，不改生产的排序或包络。
pub(super) fn verify(
    w: &mut Arena<'_, '_>, source: Source<'_>, frame: [RationalInputLimbs<'_>;4],
    table: &Table<'_>, union: &[Span], words: &[u32],
) -> Result<usize> {
    let out = Directory::read(words)?;
    let pool = table.packed.words();
    bind(frame,&out,union,|s| table.packed.records(s),w.cancel)?;
    let params = out.frame()?.inputs();
    let (area,edges,n) = counts(source)?;
    require(source.area_count() == area && source.count()? == n)?;
    let spans = table.packed.spans.as_slice();
    let order = table.order.as_slice();
    require(n == spans.len() && order.len() == n)?;
    let base = w.mark();
    let mut previous: Option<(usize,&[u32])> = None;
    for &id in order {
        observe(w.cancel)?;
        let [a,b] = *spans.get(id).ok_or_else(rejected)?;
        let (a,b) = (a.words(pool)?,b.words(pool)?);
        match source.read(id,w)? {
            Feature::Curve(edge) if id < edges => verify_edge::verify(w,params,edge,[a,b])?,
            Feature::Point(point) if id >= edges => verify_edge::verify_point(w,params,point,[a,b])?,
            _ => return Err(rejected()),
        }
        w.trim(base);
        require(compare(w,a,b)? != Greater)?;
        if let Some((prev,left)) = previous {
            let relation = compare(w,left,a)?;
            require(relation == Less || relation == Equal && prev < id)?;
        }
        previous = Some((id,a));
    }
    let mut cursor = 0;
    let mut prior = None;
    for i in 0..out.len() {
        observe(w.cancel)?;
        let [left,right] = out.interval(i)?;
        let kind = compare(w,left,right)?;
        require(kind != Greater && out.is_point(i)? == (kind == Equal))?;
        if let Some(prev) = prior { require(compare(w,prev,left)? == Less)?; }
        prior = Some(right);
        let mut reach = left;
        let first = cursor;
        while let Some(&id) = order.get(cursor) {
            let [a,b] = spans[id];
            let (a,b) = (a.words(pool)?,b.words(pool)?);
            if compare(w,a,right)? == Greater { break; }
            require(compare(w,left,a)? != Greater && compare(w,a,reach)? != Greater)?;
            require(compare(w,b,right)? != Greater)?;
            if compare(w,b,reach)? == Greater { reach = b; }
            cursor += 1;
        }
        require(first < cursor && compare(w,reach,right)? == Equal)?;
    }
    require(cursor == n)?;
    Ok(edges)
}
