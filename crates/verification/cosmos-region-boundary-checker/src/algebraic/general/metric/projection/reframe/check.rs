//! 以叉积和点积判定同线与方向，逐坐标核验两帧描述的实际点。
use super::super::{
    PublishedAlgebraicProjection as Image, candidate::Packed, check::bind, result::Directory,
    scalar::{compare,import}, super::{Arena,Point,Scalar},
};
use crate::error::{observe,require};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;

fn read(w: &mut Arena<'_,'_>, frame: [RationalInputLimbs<'_>;4]) -> Result<(Point,Point)> {
    let mut q = |i| w.rational(frame[i]).map(|id| Scalar([id,1]));
    Ok(([q(0)?,q(1)?],[q(2)?,q(3)?]))
}

fn parallel(w: &mut Arena<'_,'_>, x: Point, y: Point) -> Result<()> {
    let left = x[0].mul(w,y[1])?;
    let right = x[1].mul(w,y[0])?;
    require(left.compare(w,right)? == Equal)
}

/// @brief 无须读取生产的变换系数。检查两方向平行、锚差平行与对应点的两个坐标。
/// @post 输出的每行和原行一一对应。单点位、严格空隙、实际帧及两端完全绑定。
/// @complexity N 行共 O(N+1) 次精确比较，另计表达式与实际位长。
/// @thread_safety 只读原始和冻结目录，检查使用独立工作区，不持有生产算术索引。
pub(super) fn verify(
    w: &mut Arena<'_,'_>, source: &Image, target: [RationalInputLimbs<'_>;4],
    rows: &Packed<'_>, words: &[u32],
) -> Result<()> {
    let out = Directory::read(words)?;
    bind(target,&out,rows.spans.as_slice(),|r| rows.records(r),w.cancel)?;
    let original = Directory::read(source.0.as_slice())?;
    let n = original.len();
    require(out.len()==n)?;
    let (o,d) = read(w,original.frame()?.inputs())?;
    let (p,e) = read(w,out.frame()?.inputs())?;
    parallel(w,d,e)?;
    let diff = [o[0].sub(w,p[0])?,o[1].sub(w,p[1])?];
    parallel(w,diff,e)?;
    let (xx,yy) = (d[0].mul(w,e[0])?,d[1].mul(w,e[1])?);
    let direction = xx.add(w,yy)?.sign(w)?;
    require(direction!=Equal)?;

    let mark = w.mark();
    for old in 0..n {
        observe(w.cancel)?;
        let current = if direction==Less { n-1-old } else { old };
        let new = out.interval(current)?;
        let relation = compare(w,new[0],new[1])?;
        require(relation!=Greater && (relation==Equal)==out.is_point(current)?)?;
        require(out.is_point(current)?==original.is_point(old)?)?;
        if current>0 { require(compare(w,out.interval(current-1)?[1],new[0])?==Less)?; }
        for (side,prior) in original.interval(old)?.into_iter().enumerate() {
            let t = import(w,prior)?;
            let s = import(w,new[side ^ usize::from(direction==Less)])?;
            for k in 0..2 {
                let u = t.mul(w,d[k])?.add(w,o[k])?;
                let v = s.mul(w,e[k])?.add(w,p[k])?;
                require(u.compare(w,v)?==Equal)?;
            }
            w.trim(mark);
        }
    }
    Ok(())
}
