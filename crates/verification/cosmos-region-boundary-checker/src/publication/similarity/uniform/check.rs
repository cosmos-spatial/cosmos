use super::{Scale, fraction::Fraction, wide::Wide};
use crate::{error::{observe, rejected, require}, publication::{
    PublishedRegionGeometry::Arc, RegionRational, payload::Payload,
}};
use cosmos_foundation::{CancellationToken, Result};

/// @brief 只从源和实际冻结记录验证正缩放。逐项检查逆比例、规范编码、根分支和全部拓扑。
/// @pre 源已发布且全弧，点、边、游走和分量编号依正比例保持。相等的规范字段
/// 与同分支确定同一二次轴值，源的非平方性由有理正平方倍率保持。
/// @post 每个实际记录均被消费到尾，目录及记录完全覆盖。签发与本次源和倍率绑定。
/// @complexity N 个数值字段、J 个拓扑字、L 位许可，最坏 O(N L³+J) 时间与 O(L) 位复用暂存。
pub(super) fn verify(
    source: &Payload<'_>, target: &Payload<'_>, scale: Scale,
    work: &mut Wide<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    target.verify_directory()?;
    for id in 0..source.shape.points {
        observe(cancel)?;
        let [p, q] = [source.point(id)?, target.point(id)?];
        for (p, q) in p.0.into_iter().zip(q.0) {
            field(p.center(), q.center(), scale.linear, work)?;
            match (p.radical(), q.radical()) {
                (None, None) => (),
                (Some((s, p)), Some((t, q))) => {
                    require(core::mem::discriminant(&s) == core::mem::discriminant(&t))?;
                    field(p, q, scale.squared, work)?;
                }
                _ => return Err(rejected()),
            }
        }
    }
    let first = source.shape.points;
    for id in 0..source.shape.edges {
        observe(cancel)?;
        require(source.raw_record(first + id)?.get(..7) == target.raw_record(first + id)?.get(..7))?;
        let [Arc { h, k, radius_squared, .. }, Arc { h: x, k: y, radius_squared: r, .. }] =
            [source.edge(id)?.geometry, target.edge(id)?.geometry] else { return Err(rejected()); };
        field(h, x, scale.linear, work)?;
        field(k, y, scale.linear, work)?;
        field(radius_squared, r, scale.squared, work)?;
    }
    for id in first + source.shape.edges..source.shape.records {
        observe(cancel)?;
        let [p, q] = [source.raw_record(id)?, target.raw_record(id)?];
        require(p.len() == q.len())?;
        for (p, q) in p.chunks(256).zip(q.chunks(256)) {
            observe(cancel)?;
            require(p == q)?;
        }
    }
    Ok(())
}

fn field(source: RegionRational<'_>, target: RegionRational<'_>, factor: Fraction, work: &mut Wide<'_, '_>) -> Result<()> {
    if let (Some(source), Some(target)) = (Fraction::decode(source.into())?, Fraction::decode(target.into())?) {
        return target.check_quotient(source, factor);
    }
    work.check(source, target, factor)
}
