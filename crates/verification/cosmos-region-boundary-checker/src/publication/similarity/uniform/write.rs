use super::{Scale, fraction::Fraction, wide::Wide};
use crate::{error::{rejected, require}, publication::{
    PublishedRegionGeometry, RegionRational, encode::Writer, payload::Payload,
}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::QuadraticBranch;

/// @brief 以源编号定容或写出全部正缩放记录。
/// @pre 全弧的规范源，且倍率严格正。正相似保持点字典序、按 (h,k,ρ) 的圆载体序、
/// 水平整圆锚、半边方向、后继及左右分量。正有理平方不改变根内数的平方性。
/// @post 一对一点边和成员编码，按实际约分后的幅值字数定容。
/// @complexity 设 N 为数值字段数，J 为拓扑字数，L 为最大许可位数，时间 O(N L³+J)，
/// 额外暂存 O(L) 位。四字以内走固定算术，只为超出窄幅的字段借多字计算。
pub(super) fn write(
    input: &Payload<'_>, scale: Scale, work: &mut Wide<'_, '_>,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let shape = input.shape;
    let mut out = Writer::new(output, shape.records, cancel);
    for id in 0..shape.points {
        out.begin_record()?;
        for axis in input.point(id)?.0 {
            let radical = axis.radical();
            out.word(match radical {
                None => 0,
                Some((QuadraticBranch::Negative, _)) => 1,
                Some((QuadraticBranch::Positive, _)) => 2,
            })?;
            field(axis.center(), scale.linear, work, &mut out)?;
            if let Some((_, b)) = radical { field(b, scale.squared, work, &mut out)?; }
        }
    }
    for id in 0..shape.edges {
        out.begin_record()?;
        let PublishedRegionGeometry::Arc { h, k, radius_squared, .. } = input.edge(id)?.geometry else {
            return Err(rejected());
        };
        out.limbs(input.raw_record(shape.points + id)?.get(..7).ok_or_else(rejected)?)?;
        field(h, scale.linear, work, &mut out)?;
        field(k, scale.linear, work, &mut out)?;
        field(radius_squared, scale.squared, work, &mut out)?;
    }
    for id in shape.points + shape.edges..shape.records {
        out.begin_record()?;
        out.limbs(input.raw_record(id)?)?;
    }
    let (records, words) = out.finish()?;
    require(records == shape.records)?;
    Ok(words)
}

fn field(source: RegionRational<'_>, factor: Fraction, work: &mut Wide<'_, '_>, out: &mut Writer<'_, '_>) -> Result<()> {
    if let Some(value) = Fraction::decode(source.into())?.and_then(|v| v.multiply(factor)) {
        return value.write(out);
    }
    work.write(source, factor, out)
}
