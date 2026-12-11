use super::shape::Shape;
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, FragmentIntersectionPoint};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef};
use cosmos_region_boundary::{RegionBoundaryGeometry, RegionBoundaryNumbering, RegionComponentKind};

/// @brief 按稳定编号规划字数或写出同大小的未检记录，保存全部有理幅值与根分支。
/// @pre 输出模式独占已初始化的切片，覆盖定容字数。四种记录的边界由相邻偏移界定。
/// @complexity 时间 O(P+E+W+C+J+L)，P、E、W、C 是四种记录数，J 是成员数，
/// L 为幅值字数，定容模式不逐字访问幅值。控制空间 O(1)。
pub(super) fn encode(
    source: &RegionBoundaryNumbering<'_, '_>,
    shape: Shape,
    output: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut out = Writer::new(output, shape.records, cancel);
    for i in 0..shape.points {
        out.begin_record()?;
        out.point(source.point(i).ok_or_else(rejected)?)?;
    }
    for i in 0..shape.edges {
        out.begin_record()?;
        let edge = source.edge(i).ok_or_else(rejected)?;
        for index in [edge.endpoints[0], edge.endpoints[1], edge.walk, edge.successor,
            edge.left_component, edge.right_component] {
            out.word(index)?;
        }
        out.geometry(edge.geometry)?;
    }
    for i in 0..shape.walks {
        out.begin_record()?;
        let walk = source.walk(i).ok_or_else(rejected)?;
        out.word(walk.left_component)?;
        out.word(walk.edge_count)?;
        for position in 0..walk.edge_count {
            observe(cancel)?;
            out.word(source.walk_edge(i, position).ok_or_else(rejected)?)?;
        }
    }
    for i in 0..shape.components {
        out.begin_record()?;
        let component = source.component(i).ok_or_else(rejected)?;
        out.word(match component.kind {
            RegionComponentKind::Exterior => 0,
            RegionComponentKind::Interior => 1,
            RegionComponentKind::Hole => 2,
        })?;
        out.word(component.member_count)?;
        for position in 0..component.member_count {
            observe(cancel)?;
            out.word(source.component_member(i, position).ok_or_else(rejected)?)?;
        }
    }
    let (records, end) = out.finish()?;
    require(records == shape.records)?;
    Ok(end)
}

pub(super) struct Writer<'a, 'c> {
    output: Option<&'a mut [u32]>,
    record: usize,
    end: usize,
    cancel: CancellationToken<'c>,
}

impl<'a, 'c> Writer<'a, 'c> {
    pub(super) fn new(output: Option<&'a mut [u32]>, directory_words: usize, cancel: CancellationToken<'c>) -> Self {
        Self { output, record: 0, end: directory_words, cancel }
    }

    pub(super) fn begin_record(&mut self) -> Result<()> {
        observe(self.cancel)?;
        self.write(self.record, self.end)?;
        self.record += 1;
        Ok(())
    }

    pub(super) fn finish(self) -> Result<(usize, usize)> {
        observe(self.cancel)?;
        u32::try_from(self.end).map_err(|_| capacity_error())?;
        Ok((self.record, self.end))
    }

    pub(super) fn geometry(&mut self, geometry: RegionBoundaryGeometry<'_, '_, '_>) -> Result<()> {
        let coefficients = match geometry {
            RegionBoundaryGeometry::Segment(line) => {
                self.word(0)?;
                [line.a, line.b, line.c]
            }
            RegionBoundaryGeometry::Arc { circle, direction } => {
                self.word(match direction {
                    ArcDirection::Clockwise => 1,
                    ArcDirection::Counterclockwise => 2,
                })?;
                [circle.h, circle.k, circle.radius_squared]
            }
        };
        for coefficient in coefficients {
            self.rational(coefficient)?;
        }
        Ok(())
    }

    fn write(&mut self, index: usize, value: usize) -> Result<()> {
        let packed = u32::try_from(value).map_err(|_| capacity_error())?;
        if let Some(words) = &mut self.output {
            *words.get_mut(index).ok_or_else(rejected)? = packed;
        }
        Ok(())
    }

    pub(super) fn word(&mut self, value: usize) -> Result<()> {
        self.write(self.end, value)?;
        self.end = self.end.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    }

    pub(super) fn limbs(&mut self, limbs: &[u32]) -> Result<()> {
        let end = self.end.checked_add(limbs.len()).ok_or_else(capacity_error)?;
        if let Some(words) = &mut self.output {
            let destination = words.get_mut(self.end..end).ok_or_else(rejected)?;
            for (destination, source) in destination.chunks_mut(256).zip(limbs.chunks(256)) {
                observe(self.cancel)?;
                destination.copy_from_slice(source);
            }
        }
        self.end = end;
        Ok(())
    }

    pub(super) fn rational(&mut self, value: &RationalRef<'_, '_>) -> Result<()> {
        self.raw_rational(value.numerator().sign(), value.numerator().magnitude().limbs(), value.denominator().limbs())
    }

    pub(super) fn raw_rational(&mut self, sign: IntegerSign, numerator: &[u32], denominator: &[u32]) -> Result<()> {
        self.word(match sign {
            IntegerSign::Zero => 0,
            IntegerSign::Positive => 1,
            IntegerSign::Negative => 2,
        })?;
        self.word(numerator.len())?;
        self.word(denominator.len())?;
        self.limbs(numerator)?;
        self.limbs(denominator)
    }

    pub(super) fn coordinate(
        &mut self,
        center: &RationalRef<'_, '_>,
        radical: Option<(QuadraticBranch, &RationalRef<'_, '_>)>,
    ) -> Result<()> {
        self.word(match radical {
            None => 0,
            Some((QuadraticBranch::Negative, _)) => 1,
            Some((QuadraticBranch::Positive, _)) => 2,
        })?;
        self.rational(center)?;
        if let Some((_, radicand)) = radical { self.rational(radicand)?; }
        Ok(())
    }

    pub(super) fn point(&mut self, point: FragmentIntersectionPoint<'_, '_, '_, '_, '_>) -> Result<()> {
        match point {
            FragmentIntersectionPoint::Input(point) => {
                for value in [point.x, point.y] {
                    let radical = match (value.radicand(), value.sign()) {
                        (None, IntegerSign::Zero) => None,
                        (Some(b), IntegerSign::Negative) => Some((QuadraticBranch::Negative, b)),
                        (Some(b), IntegerSign::Positive) => Some((QuadraticBranch::Positive, b)),
                        _ => return Err(rejected()),
                    };
                    self.coordinate(value.center(), radical)?;
                }
            }
            FragmentIntersectionPoint::Constructed(point) => {
                for value in [point.x(), point.y()] {
                    let (center, radical) = value.components();
                    self.coordinate(center, radical)?;
                }
            }
        }
        Ok(())
    }
}
