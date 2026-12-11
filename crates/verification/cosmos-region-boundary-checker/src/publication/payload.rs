use super::{
    PublishedRegionComponent, PublishedRegionEdge, PublishedRegionWalk,
    RegionPoint, numbers::Record, shape::Shape,
};
use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_region_boundary::RegionComponentKind;

pub(super) struct Payload<'a> {
    pub shape: Shape,
    pub words: &'a [u32],
}

impl<'a> Payload<'a> {
    pub fn verify_directory(&self) -> Result<()> {
        self.directory().verify()
    }

    fn directory(&self) -> Directory<'a> {
        Directory { count: self.shape.records, words: self.words }
    }

    /// 读取实际封存的完整记录。只用于保持几何原字的受检迁移。
    pub(super) fn raw_record(&self, number: usize) -> Result<&'a [u32]> {
        self.directory().record_words(number)
    }

    pub fn point(&self, index: usize) -> Result<RegionPoint<'a>> {
        require(index < self.shape.points)?;
        let mut row = self.directory().record(index)?;
        let point = row.point()?;
        row.finish()?;
        Ok(point)
    }

    /// 读取两坐标的变体标记。有理幅值只按冻结记录长度跨过。
    pub fn point_is_rational(&self, index: usize) -> Result<bool> {
        require(index < self.shape.points)?;
        let mut row = self.directory().record(index)?;
        if !rational_coordinate(row.word()?)? { return Ok(false); }
        row.skip_rational()?;
        rational_coordinate(row.word()?)
    }

    pub fn edge(&self, index: usize) -> Result<PublishedRegionEdge<'a>> {
        require(index < self.shape.edges)?;
        let mut row = self.directory().record(self.shape.points + index)?;
        let endpoints = [row.word()?, row.word()?];
        let walk = row.word()?;
        let successor = row.word()?;
        let left_component = row.word()?;
        let right_component = row.word()?;
        let geometry = row.geometry()?;
        row.finish()?;
        Ok(PublishedRegionEdge { geometry, endpoints, walk, successor, left_component, right_component })
    }

    /// 跳过六个拓扑编号后读取冻结载体的变体标记。
    pub fn edge_is_segment(&self, index: usize) -> Result<bool> {
        require(index < self.shape.edges)?;
        let mut row = self.directory().record(self.shape.points + index)?;
        row.take(6)?;
        match row.word()? {
            0 => Ok(true),
            1 | 2 => Ok(false),
            _ => Err(rejected()),
        }
    }

    pub fn walk(&self, index: usize) -> Result<PublishedRegionWalk<'a>> {
        require(index < self.shape.walks)?;
        let mut row = self.directory().record(self.shape.points + self.shape.edges + index)?;
        let left_component = row.word()?;
        let count = row.word()?;
        let edges = row.take(count)?;
        row.finish()?;
        Ok(PublishedRegionWalk { left_component, edges })
    }

    pub fn component(&self, index: usize) -> Result<PublishedRegionComponent<'a>> {
        require(index < self.shape.components)?;
        let mut row = self.directory().record(self.shape.points + self.shape.edges + self.shape.walks + index)?;
        let kind = match row.word()? {
            0 => RegionComponentKind::Exterior,
            1 => RegionComponentKind::Interior,
            2 => RegionComponentKind::Hole,
            _ => return Err(rejected()),
        };
        let count = row.word()?;
        let members = row.take(count)?;
        row.finish()?;
        Ok(PublishedRegionComponent { kind, members })
    }
}

fn rational_coordinate(tag: usize) -> Result<bool> {
    match tag {
        0 => Ok(true),
        1 | 2 => Ok(false),
        _ => Err(rejected()),
    }
}

/// 目录存放各记录的起始字槽。相邻目录项或载荷尾界定记录区间。
/// 逐项检查时，首个偏移紧接目录且每个解码器消费完整非空区间，由此验证无缝覆盖。
pub(super) struct Directory<'a> {
    pub count: usize,
    pub words: &'a [u32],
}

impl<'a> Directory<'a> {
    pub fn verify(&self) -> Result<()> {
        let directory = self.words.get(..self.count).ok_or_else(rejected)?;
        match directory.first() {
            Some(&offset) => require(offset as usize == self.count),
            None => require(self.words.is_empty()),
        }
    }

    pub fn record(&self, number: usize) -> Result<Record<'a>> {
        Ok(Record::new(self.record_words(number)?))
    }

    fn record_words(&self, number: usize) -> Result<&'a [u32]> {
        require(number < self.count)?;
        let start = *self.words.get(number).ok_or_else(rejected)? as usize;
        let end = if number + 1 == self.count {
            self.words.len()
        } else {
            *self.words.get(number + 1).ok_or_else(rejected)? as usize
        };
        require(start >= self.count)?;
        self.words.get(start..end).ok_or_else(rejected)
    }
}
