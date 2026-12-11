use crate::{
    error::{observe, overflow, rejected},
    exact::{SupportCarrier, SupportPoint, SupportRational},
    payload::Shape,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalSupport, ContourClosure, SourceDirection};
use cosmos_numeric::{IntegerSign, QuadraticBranch};

pub(crate) fn shape(support: &CanonicalSupport<'_, '_, '_, '_>, cancel: CancellationToken<'_>) -> Result<Shape> {
    let points = support.point_count();
    let edges = support.edge_count();
    let contours = support.events().original_contours();
    let mut sources: usize = 0;
    for contour in contours {
        observe(cancel)?;
        sources = sources.checked_add(contour.fragments.len()).ok_or_else(overflow)?;
    }
    u32::try_from(sources).map_err(|_| overflow())?;
    let mut pieces: usize = 0;
    let mut claims: usize = 0;
    for edge in 0..edges {
        observe(cancel)?;
        for piece in support.subintervals(edge).ok_or_else(rejected)? {
            observe(cancel)?;
            pieces = pieces.checked_add(1).ok_or_else(overflow)?;
            for _ in piece.sources() {
                observe(cancel)?;
                claims = claims.checked_add(1).ok_or_else(overflow)?;
            }
        }
    }
    let headers = contours.len().checked_mul(2).ok_or_else(overflow)?;
    let directory = points.checked_add(edges).and_then(|n| n.checked_add(pieces))
        .and_then(|n| n.checked_add(headers)).ok_or_else(overflow)?;
    u32::try_from(directory).map_err(|_| overflow())?;
    Ok(Shape { contours: contours.len(), sources, points, edges, pieces, claims, directory })
}

/// @brief 以实际幅值前缀定容或写出整个未检载荷，同一遍历保证两种路径尺寸一致。
/// @pre 写出模式的已初始化切片须独占且覆盖定容值。
/// @complexity O(V+E+P+J+W) 时间和 O(1) 控制空间，W 是全部精确分量实际 limb 数。
/// @note 只复制规范有理数及分支标记，输入的坐标精度与来源顺序不变。
pub(crate) fn encode(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    shape: Shape,
    output: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::support_rows(shape, output, cancel);
    let mut first = 0;
    for (i, contour) in support.events().original_contours().iter().enumerate() {
        observe(cancel)?;
        writer.set(2 * i, first)?;
        writer.set(2 * i + 1, usize::from(matches!(contour.closure, ContourClosure::Closed)))?;
        first += contour.fragments.len();
    }
    for i in 0..shape.points {
        observe(cancel)?;
        writer.mark(i)?;
        let point = support.point(i).ok_or_else(rejected)?;
        writer.point(SupportPoint::from_intersection(&point))?;
    }
    let mut piece_index = 0;
    for i in 0..shape.edges {
        observe(cancel)?;
        let edge = support.edge(i).ok_or_else(rejected)?;
        writer.mark(shape.points + i)?;
        writer.word(edge.endpoints[0])?;
        writer.word(edge.endpoints[1])?;
        writer.word(piece_index)?;
        let count_position = writer.end;
        writer.word(0)?;
        match edge.carrier.into() {
            SupportCarrier::Line { a, b, c } => writer.carrier(0, [a, b, c])?,
            SupportCarrier::Circle { h, k, radius_squared } => writer.carrier(1, [h, k, radius_squared])?,
        }
        let first = piece_index;
        for piece in support.subintervals(i).ok_or_else(rejected)? {
            observe(cancel)?;
            writer.mark(shape.points + shape.edges + piece_index)?;
            let claim_position = writer.end;
            writer.word(0)?;
            let [start, end] = piece.endpoints();
            writer.point(SupportPoint::from_intersection(&start))?;
            writer.point(SupportPoint::from_intersection(&end))?;
            let mut claims = 0;
            for (source, direction) in piece.sources() {
                observe(cancel)?;
                writer.word(source)?;
                writer.word(usize::from(direction == SourceDirection::Reverse))?;
                claims += 1;
            }
            writer.set(claim_position, claims)?;
            piece_index += 1;
        }
        writer.set(count_position, piece_index - first)?;
    }
    writer.finish()
}

pub(crate) struct Writer<'a, 'c> {
    output: Option<&'a mut [u32]>,
    end: usize,
    header: usize,
    cancel: CancellationToken<'c>,
}

impl<'a, 'c> Writer<'a, 'c> {
    pub(crate) fn support_rows(
        shape: Shape, output: Option<&'a mut [u32]>, cancel: CancellationToken<'c>,
    ) -> Self {
        Self { output, end: shape.directory, header: shape.contours * 2, cancel }
    }

    pub(crate) fn point_rows(
        count: usize,
        output: Option<&'a mut [u32]>,
        cancel: CancellationToken<'c>,
    ) -> Self {
        Self { output, end: count, header: 0, cancel }
    }

    pub(crate) fn finish(self) -> Result<usize> {
        observe(self.cancel)?;
        u32::try_from(self.end).map_err(|_| overflow())?;
        Ok(self.end)
    }

    pub(crate) fn set(&mut self, index: usize, value: usize) -> Result<()> {
        let packed = u32::try_from(value).map_err(|_| overflow())?;
        if let Some(output) = &mut self.output {
            *output.get_mut(index).ok_or_else(rejected)? = packed;
        }
        Ok(())
    }

    pub(crate) fn mark(&mut self, index: usize) -> Result<()> {
        self.set(self.header + index, self.end)
    }

    pub(crate) fn word(&mut self, value: usize) -> Result<()> {
        self.set(self.end, value)?;
        self.end = self.end.checked_add(1).ok_or_else(overflow)?;
        Ok(())
    }

    fn limbs(&mut self, limbs: &[u32]) -> Result<()> {
        let end = self.end.checked_add(limbs.len()).ok_or_else(overflow)?;
        if let Some(output) = &mut self.output {
            let destination = output.get_mut(self.end..end).ok_or_else(rejected)?;
            for (dst, src) in destination.chunks_mut(256).zip(limbs.chunks(256)) {
                observe(self.cancel)?;
                dst.copy_from_slice(src);
            }
        }
        self.end = end;
        Ok(())
    }

    fn rational(&mut self, value: SupportRational<'_>) -> Result<()> {
        self.word(match value.sign {
            IntegerSign::Zero => 0,
            IntegerSign::Positive => 1,
            IntegerSign::Negative => 2,
        })?;
        self.word(value.numerator.len())?;
        self.word(value.denominator.len())?;
        self.limbs(value.numerator)?;
        self.limbs(value.denominator)
    }

    pub(crate) fn carrier(&mut self, kind: usize, values: [SupportRational<'_>; 3]) -> Result<()> {
        self.word(kind)?;
        for value in values {
            self.rational(value)?;
        }
        Ok(())
    }

    pub(crate) fn point(&mut self, point: SupportPoint<'_>) -> Result<()> {
        for coordinate in point.0 {
            self.word(match coordinate.radical {
                None => 0,
                Some((QuadraticBranch::Negative, _)) => 1,
                Some((QuadraticBranch::Positive, _)) => 2,
            })?;
            self.rational(coordinate.center)?;
            if let Some((_, radical)) = coordinate.radical {
                self.rational(radical)?;
            }
        }
        Ok(())
    }
}
