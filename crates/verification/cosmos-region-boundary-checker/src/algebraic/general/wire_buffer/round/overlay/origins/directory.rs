use crate::algebraic::{AlgebraicBoundaryPieceView, AlgebraicScalarView, PublishedErosion};
use cosmos_memory::SharedBuffer;

/// 一条余线及其开部的全部来源。两侧各自按原始输入出现号严格递增。
pub struct RoundIntersectionCurve<'a> {
    pub geometry: AlgebraicBoundaryPieceView<'a>,
    pub left: &'a [u32],
    pub right: &'a [u32],
}

/// 一个孤点及所有在此处接触的原料。每个原号无论入射多少条边都只列一次。
pub struct RoundIntersectionPoint<'a> {
    pub coordinates: [AlgebraicScalarView<'a>;2],
    pub left: &'a [u32],
    pub right: &'a [u32],
}

/// 私有绑定的完整普通交和原始出现目录。两者不可分别换绑。
pub struct PublishedRoundIntersectionTrace {
    pub(super) parts: PublishedErosion,
    pub(super) index: Option<SharedBuffer<u32>>,
}

impl PublishedRoundIntersectionTrace {
    pub fn intersection(&self) -> &PublishedErosion { &self.parts }
    pub fn into_intersection(self) -> PublishedErosion { self.parts }

    /// 目录随本报告独占，外部只能借读原号切片。移出普通交时目录不随几何转移。
    /// 常数时间取得完整载荷和控制布局的实占，纯面积及空交无目录。
    pub fn index_allocation_bytes(&self) -> u64 {
        self.index.as_ref().map_or(0, SharedBuffer::allocation_bytes)
    }

    /// 以同一曲段号读几何和两侧连续的原号表，无分配。
    pub fn curve(&self,index:usize) -> Option<RoundIntersectionCurve<'_>> {
        let table = Table::read(self.index.as_ref()?.as_slice())?;
        if index >= table.curves { return None; }
        let [left,right] = table.row(index)?;
        let geometry = self.parts.curves.piece(index)?;
        Some(RoundIntersectionCurve { geometry,left,right })
    }

    /// 孤点在目录中接在全部余线之后。两侧原号均从零起算，无分配。
    pub fn point(&self,index:usize) -> Option<RoundIntersectionPoint<'_>> {
        let table = Table::read(self.index.as_ref()?.as_slice())?;
        if index >= table.points { return None; }
        let [left,right] = table.row(table.curves+index)?;
        let coordinates = self.parts.points.point(index)?;
        Some(RoundIntersectionPoint { coordinates,left,right })
    }
}

/// 头两个字为曲段数与孤点数。每行两列，连续范围共用尾部偏移。
pub(super) struct Table<'a> {
    pub(super) curves: usize,
    pub(super) points: usize,
    pub(super) offsets: &'a [u32],
    pub(super) labels: &'a [u32],
}

impl<'a> Table<'a> {
    pub(super) fn read(words: &'a [u32]) -> Option<Self> {
        let [a,b,rest @ ..] = words else { return None; };
        let (curves,points) = (*a as usize,*b as usize);
        let n = curves.checked_add(points)?.checked_mul(2)?.checked_add(1)?;
        let (offsets,labels) = rest.split_at_checked(n)?;
        Some(Self { curves,points,offsets,labels })
    }

    pub(super) fn row(&self,index:usize) -> Option<[&'a [u32]; 2]> {
        if index >= self.curves + self.points { return None; }
        let [x,y,z] = self.offsets[2*index..2*index+3] else { return None; };
        Some([self.labels.get(x as usize..y as usize)?,self.labels.get(y as usize..z as usize)?])
    }
}
