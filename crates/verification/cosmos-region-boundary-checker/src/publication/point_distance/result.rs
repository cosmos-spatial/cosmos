use super::{NearestArc, super::{RegionCoordinate, RegionPoint, numbers::Record, payload::Directory}};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::SharedBuffer;

mod indexed;
pub use indexed::IndexedPointRegionDistances;

/// 一条非空最近几何记录。距离为 nm²，点和弧保持源坐标系。
pub struct NearestMaterial<'a> {
    pub squared_distance: RegionCoordinate<'a>,
    points: &'a [u32],
    arcs: &'a [u32],
    point_count: usize,
    arc_count: usize,
}

impl<'a> NearestMaterial<'a> {
    pub fn point_count(&self) -> usize { self.point_count }
    pub fn arc_count(&self) -> usize { self.arc_count }

    /// 依序借出全部孤立精确点。无分配，按冻结字数线性读取。
    pub fn points(&self) -> impl ExactSizeIterator<Item = RegionPoint<'a>> {
        let mut row = Record::new(self.points);
        (0..self.point_count).map(move |_| row.point().expect("已核最近点"))
    }

    /// 依序借出全部最大闭弧。整圆只占一个记录。
    pub fn arcs(&self) -> impl ExactSizeIterator<Item = NearestArc<'a>> {
        let mut row = Record::new(self.arcs);
        (0..self.arc_count).map(move |_| read_arc(&mut row).expect("已核最近弧"))
    }

    /// 签发只在全部字段及实际字数已经认证后建立可公开读取的 owner。
    pub(super) fn validate_records(&self, cancel: CancellationToken<'_>) -> Result<()> {
        let mut points = Record::new(self.points);
        for _ in 0..self.point_count { observe(cancel)?; points.point()?; }
        points.finish()?;
        let mut arcs = Record::new(self.arcs);
        for _ in 0..self.arc_count { observe(cancel)?; read_arc(&mut arcs)?; }
        arcs.finish()
    }
}

fn read_arc<'a>(row: &mut Record<'a>) -> Result<NearestArc<'a>> {
    match row.word()? {
        0 => Ok(NearestArc::Arc { start: row.point()?, end: row.point()? }),
        1 => Ok(NearestArc::Circle),
        _ => Err(rejected()),
    }
}

/// 查询坐标按原序保留。空区域对应没有最近几何的独立记录。
pub struct PointRegionDistance<'a> {
    pub query: [i32; 2],
    pub nearest: Option<NearestMaterial<'a>>,
}

/// 同一调用持有的结算数据；建板及成功后的读取另计。
#[derive(Clone, Copy, Debug)]
pub struct PointRegionDistanceCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
    /// 构造实际考察的距离边数，包括到材料边界的查询。
    pub evaluated_edges: usize,
    /// 独立核验实际考察的距离边数，包含更宽闭盒条件保留的边。
    pub checked_edges: usize,
    /// 用已核补分量边界缩减距离扫描的查询个数。
    pub localized_queries: usize,
    /// 使用已认证逐边闭盒树的查询数。
    pub indexed_queries: usize,
}

/// 按输入次序独立保存的结果，包括重复点。源 Region、输入切片及暂存释放后可继续读取。
pub struct PointRegionDistances {
    pub(super) words: SharedBuffer<u32>,
    pub(super) count: usize,
    pub(super) cost: PointRegionDistanceCost,
}

impl PointRegionDistances {
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }
    pub fn cost(&self) -> PointRegionDistanceCost { self.cost }

    /// O(1) 借出给定查询记录，越界返回 None。枚举最近几何的费用另计。
    pub fn get(&self, index: usize) -> Option<PointRegionDistance<'_>> {
        let directory = Directory { words: self.words.as_slice(), count: self.count };
        read(directory, index).ok()
    }

    /// 依输入顺序借出全部记录。重复查询保持独立编号。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = PointRegionDistance<'_>> {
        (0..self.count).map(|index| self.get(index).expect("已核最近材料"))
    }
}

pub(super) fn read<'a>(directory: Directory<'a>, index: usize) -> Result<PointRegionDistance<'a>> {
    let mut row = directory.record(index)?;
    let query = [row.word()? as u32 as i32, row.word()? as u32 as i32];
    let nearest = match row.word()? {
        0 => { row.finish()?; None },
        1 => {
            let squared_distance = row.coordinate()?;
            let (point_count, arc_count) = (row.word()?, row.word()?);
            let points_len = row.word()?;
            let points = row.take(points_len)?;
            require(point_count != 0 || arc_count != 0)?;
            Some(NearestMaterial { squared_distance, points, arcs: row.remaining(), point_count, arc_count })
        }
        _ => return Err(rejected()),
    };
    Ok(PointRegionDistance { query, nearest })
}
