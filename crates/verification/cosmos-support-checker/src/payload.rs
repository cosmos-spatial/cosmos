use crate::{
    error::rejected,
    exact::{SupportCarrier, SupportCoordinate, SupportPoint, SupportRational},
};
use cosmos_foundation::Result;
use cosmos_intersection::SourceDirection;
use cosmos_numeric::{IntegerSign, QuadraticBranch};

/// 规范边及其必要点编号。直线按字典序，圆从起点逆时针到终点。
pub struct SupportEdge<'a> {
    pub carrier: SupportCarrier<'a>,
    pub endpoints: [usize; 2],
    pub(crate) first_piece: usize,
    pub(crate) piece_count: usize,
}

impl SupportEdge<'_> {
    pub fn subinterval_count(&self) -> usize { self.piece_count }
}

/// 沿规范边参考正向的子区间，来源解释开间。两端可为普通点。
pub struct SupportSubinterval<'a> {
    pub endpoints: [SupportPoint<'a>; 2],
    pub(crate) claims: &'a [u32],
}

impl SupportSubinterval<'_> {
    /// 按原轮廓的逐片段展平编号读取，每次 O(1)。编号只在本批中有效。
    pub fn sources(&self) -> impl ExactSizeIterator<Item = (usize, SourceDirection)> + '_ {
        self.claims.chunks_exact(2).map(|row| {
            (row[0] as usize, if row[1] == 0 { SourceDirection::Forward } else { SourceDirection::Reverse })
        })
    }
}

/// 前缀是点、边、子区间三张记录偏移表，其余为自描述的精确幅值和关联记录。
#[derive(Clone, Copy)]
pub(crate) struct Shape {
    pub contours: usize,
    pub sources: usize,
    pub points: usize,
    pub edges: usize,
    pub pieces: usize,
    pub claims: usize,
    pub directory: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct Payload<'a> {
    pub shape: Shape,
    pub words: &'a [u32],
}

impl<'a> Payload<'a> {
    pub fn contour(self, index: usize) -> Result<(usize, bool)> {
        if index >= self.shape.contours {
            return Err(rejected());
        }
        let row = self.words.get(index * 2..index * 2 + 2).ok_or_else(rejected)?;
        if row[1] > 1 { return Err(rejected()); }
        Ok((row[0] as usize, row[1] != 0))
    }

    fn record(self, number: usize) -> Result<Reader<'a>> {
        let offset = *self.words.get(self.shape.contours * 2 + number).ok_or_else(rejected)? as usize;
        if offset < self.shape.directory {
            return Err(rejected());
        }
        Ok(Reader(self.words.get(offset..).ok_or_else(rejected)?))
    }

    pub fn point(self, index: usize) -> Result<SupportPoint<'a>> {
        if index >= self.shape.points {
            return Err(rejected());
        }
        self.record(index)?.point()
    }

    pub fn edge(self, index: usize) -> Result<SupportEdge<'a>> {
        if index >= self.shape.edges {
            return Err(rejected());
        }
        self.record(self.shape.points + index)?.edge()
    }

    pub fn piece(self, index: usize) -> Result<SupportSubinterval<'a>> {
        if index >= self.shape.pieces {
            return Err(rejected());
        }
        self.record(self.shape.points + self.shape.edges + index)?.piece()
    }
}

struct Reader<'a>(&'a [u32]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u32]> {
        let (head, tail) = self.0.split_at_checked(count).ok_or_else(rejected)?;
        self.0 = tail;
        Ok(head)
    }

    fn word(&mut self) -> Result<usize> { Ok(self.take(1)?[0] as usize) }

    fn edge(&mut self) -> Result<SupportEdge<'a>> {
        let endpoints = [self.word()?, self.word()?];
        let first_piece = self.word()?;
        let piece_count = self.word()?;
        let kind = self.word()?;
        let [a, b, c] = [self.rational()?, self.rational()?, self.rational()?];
        let carrier = match kind {
            0 => SupportCarrier::Line { a, b, c },
            1 => SupportCarrier::Circle { h: a, k: b, radius_squared: c },
            _ => return Err(rejected()),
        };
        Ok(SupportEdge { carrier, endpoints, first_piece, piece_count })
    }

    fn piece(&mut self) -> Result<SupportSubinterval<'a>> {
        let count = self.word()?.checked_mul(2).ok_or_else(rejected)?;
        let endpoints = [self.point()?, self.point()?];
        Ok(SupportSubinterval { endpoints, claims: self.take(count)? })
    }

    fn rational(&mut self) -> Result<SupportRational<'a>> {
        let sign = match self.word()? {
            0 => IntegerSign::Zero,
            1 => IntegerSign::Positive,
            2 => IntegerSign::Negative,
            _ => return Err(rejected()),
        };
        let n = self.word()?;
        let d = self.word()?;
        Ok(SupportRational { sign, numerator: self.take(n)?, denominator: self.take(d)? })
    }

    fn coordinate(&mut self) -> Result<SupportCoordinate<'a>> {
        let kind = self.word()?;
        let center = self.rational()?;
        let radical = match kind {
            0 => None,
            1 => Some((QuadraticBranch::Negative, self.rational()?)),
            2 => Some((QuadraticBranch::Positive, self.rational()?)),
            _ => return Err(rejected()),
        };
        Ok(SupportCoordinate { center, radical })
    }

    fn point(&mut self) -> Result<SupportPoint<'a>> {
        Ok(SupportPoint([self.coordinate()?, self.coordinate()?]))
    }
}

/// 解码一条有界的精确点记录，整行必须恰好消费。
pub(crate) fn read_point_row(words: &[u32]) -> Result<SupportPoint<'_>> {
    let mut reader = Reader(words);
    let point = reader.point()?;
    crate::error::require(reader.0.is_empty())?;
    Ok(point)
}

/// 解码有界的规范边记录，并检查实际行结束位置。
pub(crate) fn read_edge_row(words: &[u32]) -> Result<SupportEdge<'_>> {
    let mut reader = Reader(words);
    let edge = reader.edge()?;
    crate::error::require(reader.0.is_empty())?;
    Ok(edge)
}

/// 解码有界的边子区间记录，并检查实际行结束位置。
pub(crate) fn read_piece_row(words: &[u32]) -> Result<SupportSubinterval<'_>> {
    let mut reader = Reader(words);
    let piece = reader.piece()?;
    crate::error::require(reader.0.is_empty())?;
    Ok(piece)
}
