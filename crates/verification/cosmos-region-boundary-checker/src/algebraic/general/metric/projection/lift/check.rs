//! 从源冻结的有理中心、根内数和支号独立判定实际值。检查不构造原平方根。
use super::super::{
    candidate::Packed,check::bind,result::Directory,scalar::{compare,import},super::{Arena,Scalar},
};
use crate::{PublishedLineProjection,RegionCoordinate,error::{observe,rejected,require}};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_numeric::QuadraticBranch;

/// 两个相反的根具有同一平方，必须对差值而非端点本身判号。
fn endpoint(w: &mut Arena<'_, '_>, old: RegionCoordinate<'_>, words: &[u32]) -> Result<()> {
    let actual = import(w,words)?;
    let center = Scalar([w.rational(old.center().into())?,1]);
    let delta = actual.sub(w,center)?;
    let Some((branch,radicand)) = old.radical() else { return require(delta.sign(w)? == Equal); };
    let b = Scalar([w.rational(radicand.into())?,1]);
    require(delta.square(w)?.compare(w,b)? == Equal)?;
    let expected = match b.sign(w)? {
        Less => return Err(rejected()),
        Equal => Equal,
        Greater => match branch {
            QuadraticBranch::Negative => Less,
            QuadraticBranch::Positive => Greater,
        },
    };
    require(delta.sign(w)? == expected)
}

/// @brief 原目录一一对应，判定参数帧、单点标记、端点的达值与行间严格分离。
/// @complexity 逐行读取原端和新端，线性次精确比较。重放展开按实际位长计。
pub(super) fn verify(
    w: &mut Arena<'_, '_>, source: &PublishedLineProjection, packed: &Packed<'_>, words: &[u32],
) -> Result<()> {
    let out = Directory::read(words)?;
    let frame = source.frame()?;
    let [ox,oy] = frame.origin;
    let [dx,dy] = frame.direction;
    let original = [ox.into(),oy.into(),dx.into(),dy.into()];
    bind(original,&out,packed.spans.as_slice(),|row| packed.records(row),w.cancel)?;
    require(out.len() == source.interval_count())?;
    let mark = w.mark();
    for i in 0..out.len() {
        observe(w.cancel)?;
        let row = source.interval(i).ok_or_else(rejected)?;
        let [a,b] = out.interval(i)?;
        require(out.is_point(i)? == row.is_point)?;
        let expected = if row.is_point { Equal } else { Less };
        require(compare(w,a,b)? == expected)?;
        if i > 0 { require(compare(w,out.interval(i-1)?[1],a)? == Less)?; }
        endpoint(w,row.start,a)?;
        w.trim(mark);
        endpoint(w,row.end,b)?;
        w.trim(mark);
    }
    Ok(())
}
