//! 整项分类、原始参考点归属及可选的原边追溯。分量取自同一查询。
use super::*;

/// 每项支撑的首尾参考点在查询表中相邻。点和整圆各保留同一参考点的两次位置。
pub struct RegionRoundSegmentPlacements<'a> {
    pub(super) endpoints:RegionComponentLocations<'a>,
    pub(super) kinds:Option<SharedBuffer<u32>>,
}

impl RegionRoundSegmentPlacements<'_> {
    pub fn len(&self) -> usize { self.endpoints.len()/2 }
    pub fn is_empty(&self) -> bool { self.endpoints.is_empty() }

    /// 按原位置 O(1) 取整项分类。越界为 None。
    pub fn get(&self,i:usize) -> Option<RoundSegmentPlacement> {
        placement_at(&self.kinds, i)
    }

    /// 原始起点位置，点取自身，整圆取 through。零径亦可读取。
    pub fn start(&self,i:usize) -> Option<Location<'_>> {
        self.endpoints.get(i.checked_mul(2)?)
    }

    /// 原始终点位置，点取自身，整圆取 through。零径亦可读取。
    pub fn end(&self,i:usize) -> Option<Location<'_>> {
        self.endpoints.get(i.checked_mul(2)?.checked_add(1)?)
    }
}

/// 位置码是冻结表内的明示整数，不依赖枚举存储布局。
pub(super) fn placement_at(kinds: &Option<SharedBuffer<u32>>, i: usize) -> Option<RoundSegmentPlacement> {
    use RoundSegmentPlacement::*;
    Some(match *kinds.as_ref()?.as_slice().get(i)? {
        0 => Empty,
        1 => StrictlyInside,
        2 => CoveredWithContact,
        3 => Straddles,
        4 => Touches,
        5 => Disjoint,
        _ => return None,
    })
}

/// 与一项正宽圆端材料相遇的闭规范边。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct RoundSegmentBoundaryHit {
    /// 普通区域的 edge 号或代数区域的 boundary_piece 号。
    pub piece:usize,
    /// 目标有向边两侧的真实分量。
    pub components:RegionPieceComponents,
    /// 原边至少一点在圆端材料的开内部。为假时仅接触边界。
    pub enters_interior:bool,
}

/// 与整项位置共用同一输入目录及端点归属的原边命中表。
pub struct RegionRoundSegmentTrace<'a> {
    pub(super) placements:RegionRoundSegmentPlacements<'a>,
    pub(super) hits:Option<SharedBuffer<u32>>,
}

impl<'a> RegionRoundSegmentTrace<'a> {
    pub fn placements(&self) -> &RegionRoundSegmentPlacements<'a> { &self.placements }
    /// O(1) 返回本次输入的命中原边数，越界为 None。
    pub fn hit_count(&self,q:usize) -> Option<usize> {
        disk_hits::count(self.placements.len(),self.hits.as_ref().map(|v| v.as_slice()),q)
    }

    /// O(1) 取按原号递增的第 k 项。无效请求或越界为 None。
    pub fn hit(&self,q:usize,k:usize) -> Option<RoundSegmentBoundaryHit> {
        let (piece,enters_interior) = disk_hits::hit(
            self.placements.len(),self.hits.as_ref().map(|v| v.as_slice()),q,k,
        )?;
        let components = self.placements.endpoints._index.piece(piece)?;
        Some(RoundSegmentBoundaryHit { piece,components,enters_interior })
    }
}
