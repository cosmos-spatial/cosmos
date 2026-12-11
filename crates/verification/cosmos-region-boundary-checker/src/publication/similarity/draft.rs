use super::{numeric::{Image, Read, circle, input_bits, line, point_view}, super::{
    PublishedRegionGeometry, encode::Writer, payload::Payload, shape::Shape,
}};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalSimilarity;
use cosmos_numeric::{FieldStorage, NaturalCapacity};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 候选按源点和边顺序保存完整有理系数与二次根，不借输入幅值。该目录尚未规范编号。
pub(super) struct Draft<'l> {
    storage: BudgetedScratch<'l, u32>,
    shape: Shape,
}

impl<'l> Draft<'l> {
    pub(super) fn build(
        source: &Payload<'_>, transform: &RationalSimilarity<'_, '_, '_>, read: &mut Read<'_, '_>,
        image: &mut Image<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let shape = Shape::from_counts(source.shape.points, source.shape.edges, 0, 0)?;
        let words = write(source, shape, transform, read, image, None, cancel)?;
        let mut storage = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        require(write(source, shape, transform, read, image, Some(storage.as_mut_slice()), cancel)? == words)?;
        Ok(Self { storage, shape })
    }

    pub(super) fn payload(&self) -> Payload<'_> {
        Payload { shape: self.shape, words: self.storage.as_slice() }
    }

    /// @brief 从同一源及参数核对所有实际候选几何。核验实际分量重新取宽，
    /// 对点以逆等式、直线以拉回关联、圆以圆心逆等式和平方尺度核对。
    /// 认证只借该不可变候选，不签发通用几何装配资格。
    pub(super) fn verify<'a>(
        &'a self, source: &'a Payload<'a>, transform: &'a RationalSimilarity<'_, '_, '_>, parameter_bits: u64,
        ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<CheckedImage<'a>> {
        let data = self.payload();
        data.verify_directory()?;
        require(data.shape.points == source.shape.points && data.shape.edges == source.shape.edges)?;
        let height = input_bits(&data, cancel)?.max(input_bits(source, cancel)?).max(parameter_bits);
        let mut read = Read::new(height, ledger, cancel)?;
        // H 包括实际源、像与参数。共同根基的有理系数至多 H+1 位，
        // 两项线性根系数至多 4(H+1) 位，再平方并乘以根内数至多 9(H+1)+2 位。
        // 有理中心、线常数消元和圆半径只需更短的定长链。64(H+1) 包括四则的进位与 GCD 槽。
        let height = height.checked_add(1).and_then(|n| n.checked_mul(64)).ok_or_else(capacity_error)?;
        let width = NaturalCapacity::for_max_bits(height)?.limb_capacity();
        let words = FieldStorage::<16>::words([width; 16], width)?;
        let mut work = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        let mut fields = FieldStorage::from_buffer(work.as_mut_slice(), [width; 16], width)?;
        for id in 0..data.shape.points {
            observe(cancel)?;
            let [p, q] = [read.point(source.point(id)?)?, read.point(data.point(id)?)?];
            let [p, q] = [p.view(&mut read)?, q.view(&mut read)?];
            require(transform.checks_point_image(point_view(&p), point_view(&q), &mut fields, cancel)?)?;
        }
        for id in 0..data.shape.edges {
            observe(cancel)?;
            let [p, q] = [source.edge(id)?, data.edge(id)?];
            let [a, b] = [read.geometry(p.geometry)?, read.geometry(q.geometry)?];
            use PublishedRegionGeometry::{Arc, Segment};
            let valid = match (p.geometry, q.geometry) {
                (Segment { .. }, Segment { .. }) => transform.checks_line_image(line(&a), line(&b), &mut fields, cancel)?,
                (Arc { direction: p, .. }, Arc { direction: q, .. }) => {
                    core::mem::discriminant(&p) == core::mem::discriminant(&q)
                        && transform.checks_circle_image(circle(&a), circle(&b), &mut fields, cancel)?
                }
                _ => false,
            };
            require(valid && q.endpoints == p.endpoints && q.walk == p.walk && q.successor == p.successor
                && q.left_component == p.left_component && q.right_component == p.right_component)?;
        }
        Ok(CheckedImage { source, data, reverse: transform.reverses_orientation() })
    }
}

pub(super) struct CheckedImage<'a> {
    pub(super) source: &'a Payload<'a>,
    pub(super) data: Payload<'a>,
    pub(super) reverse: bool,
}

fn write(
    source: &Payload<'_>, shape: Shape, transform: &RationalSimilarity<'_, '_, '_>, read: &mut Read<'_, '_>,
    image: &mut Image<'_>, out: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(out, shape.records, cancel);
    for id in 0..shape.points {
        writer.begin_record()?;
        let p = read.point(source.point(id)?)?;
        let p = p.view(read)?;
        image.point(transform, point_view(&p), &mut writer, cancel)?;
    }
    for id in 0..shape.edges {
        writer.begin_record()?;
        let edge = source.edge(id)?;
        for value in [edge.endpoints[0], edge.endpoints[1], edge.walk, edge.successor, edge.left_component, edge.right_component] {
            writer.word(value)?;
        }
        let geom = read.geometry(edge.geometry)?;
        image.geometry(transform, edge.geometry, &geom, &mut writer, cancel)?;
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}
