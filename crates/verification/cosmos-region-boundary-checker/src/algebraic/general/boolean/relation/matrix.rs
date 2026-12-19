use super::{D, Result, CancellationToken};
use crate::RegionPointLocation::{self as Location, Boundary, Exterior, Interior};
use crate::algebraic::general::{events::Arrangement, topology::Coverage};
use crate::error::{capacity_error, observe, require};
use D::{Area, Curve, Empty, Point};

/// 两份有界二维正则闭材料的九种位置组合。每格只保留最高维度。
/// 所有读操作均为 O(1)，不分配。被覆盖的低维信息用分维普通交另取。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionRelation {
    pub(super) cells: [[D; 3]; 3],
}

impl RegionRelation {
    /// 只供静态报告从已核冻结的九格字恢复，顺序固定为内、边、外。
    pub(in crate::algebraic::general) fn from_cells(cells: [[D; 3]; 3]) -> Self { Self { cells } }

    /// 左侧处于 row、右侧处于 column 的点集的最高维度。
    pub fn dimension(self, row: Location, column: Location) -> D {
        self.cells[row as usize][column as usize]
    }

    /// 普通闭集合交的最高维，包含双方的边界。
    pub fn intersection_dimension(self) -> D {
        if self.dimension(Interior, Interior) == Area { return Area; }
        // 无共同开面时，若任一方内部碰到对方边界，正则闭性会推出共同开面。
        self.dimension(Boundary, Boundary)
    }

    /// 至少有一个公共点。
    pub fn intersects(self) -> bool { self.intersection_dimension() != Empty }

    /// 有公共点且没有共同内部。
    pub fn touches(self) -> bool { matches!(self.intersection_dimension(), Point | Curve) }

    /// 左侧覆盖右侧，允许贴边。任何材料均覆盖空集。
    pub fn covers(self) -> bool {
        self.dimension(Exterior, Interior) == Empty && self.dimension(Exterior, Boundary) == Empty
    }

    /// 左侧完全被右侧覆盖，允许相等或左侧为空。
    pub fn covered_by(self) -> bool {
        self.dimension(Interior, Exterior) == Empty && self.dimension(Boundary, Exterior) == Empty
    }

    /// 右侧非空，且全部在左侧的开内部。排除内切和贴边。
    pub fn contains_in_interior(self) -> bool {
        self.dimension(Interior, Interior) == Area && self.covers()
            && self.dimension(Boundary, Interior) == Empty && self.dimension(Boundary, Boundary) == Empty
    }

    /// 两份材料是同一个点集，包含两空的情形。
    pub fn same_set(self) -> bool { self.covers() && self.covered_by() }

    /// 有共同开面且互不覆盖。
    pub fn overlaps(self) -> bool {
        self.dimension(Interior, Interior) == Area && !self.covers() && !self.covered_by()
    }

    fn include(&mut self, [row,col]: [Location; 2], d: D) {
        let slot = &mut self.cells[row as usize][col as usize];
        if matches!((*slot,d), (Empty,_) | (Point,Curve | Area) | (Curve,Area)) { *slot = d; }
    }
}

fn position(lo: i64, hi: i64) -> Location {
    if lo != hi { Boundary } else if lo == 1 { Interior } else { Exterior }
}

/// @pre 已核验每个真实开扇区的两侧 0/1 成员位和每个顶点的出半边环。
/// @post 开面、开边、点分别入格，顶点相切处仍遍历所有真实扇区。
/// @complexity O(V+E) 时间，O(1) 附加存储。
pub(super) fn classify(
    a: &Arrangement<'_>, coverage: &Coverage<'_, 2>, cancel: CancellationToken<'_>,
) -> Result<RegionRelation> {
    let mut result = RegionRelation { cells: [[Empty; 3]; 3] };
    // 有界区域以外恒有开面，尤其当两份材料都没有边界时。
    result.include([Exterior,Exterior], Area);
    a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
    for i in 0..a.atoms.len() {
        observe(cancel)?;
        let l = coverage.scores(2*i);
        let r = coverage.scores(2*i+1);
        for face in [l,r] { result.include(face.map(|x| position(x,x)), Area); }
        result.include(core::array::from_fn(|k| position(l[k],r[k])), Curve);
    }
    for v in 0..a.vertices.len() {
        observe(cancel)?;
        let ring = coverage.ring(v);
        require(!ring.is_empty())?;
        let (mut low,mut high) = ([1i64; 2], [0i64; 2]);
        for &half in ring {
            observe(cancel)?;
            let scores = coverage.scores(half);
            for k in 0..2 {
                low[k] = low[k].min(scores[k]);
                high[k] = high[k].max(scores[k]);
            }
        }
        result.include(core::array::from_fn(|k| position(low[k],high[k])), Point);
    }
    Ok(result)
}
