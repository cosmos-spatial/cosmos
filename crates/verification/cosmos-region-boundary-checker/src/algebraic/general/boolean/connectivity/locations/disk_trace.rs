//! 逐盘原边列表。分量从同次查询的权威目录读取。
use super::*;
use crate::Disk;

/// 每个被圆盘命中的闭规范边保留一条记录。多个不同原号可在同一点命中。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct DiskBoundaryHit {
    /// 普通区域为 edge 号，代数区域为 boundary_piece 号。
    pub piece:usize,
    /// 原边左侧的开材料及所属闭材料，右侧的孔或外部。
    pub components:RegionPieceComponents,
    /// 至少一点在开盘内。为假表示仅与圆周接触，包括正长重合。
    pub enters_interior:bool,
}

/// 原盘顺序、圆心位置和命中原边共用同一连通查询，圆盘数组可先释放。
pub struct RegionDiskTrace<'a> {
    pub(super) placements:RegionDiskPlacements<'a>,
    pub(super) hits:Option<SharedBuffer<u32>>,
}

impl<'a> RegionDiskTrace<'a> {
    /// 同次整盘分类及圆心归属。
    pub fn placements(&self) -> &RegionDiskPlacements<'a> { &self.placements }

    /// O(1) 查第 q 个盘的命中原边数，越界为 None。
    pub fn hit_count(&self,q:usize) -> Option<usize> {
        disk_hits::count(self.placements.len(),self.hits.as_ref().map(|v| v.as_slice()),q)
    }

    /// O(1) 取按原号递增的第 k 项。无效请求或越界为 None。
    pub fn hit(&self,q:usize,k:usize) -> Option<DiskBoundaryHit> {
        let (piece,enters_interior) = disk_hits::hit(
            self.placements.len(),self.hits.as_ref().map(|v| v.as_slice()),q,k,
        )?;
        let components = self.placements.centers._index.piece(piece)?;
        Some(DiskBoundaryHit { piece,components,enters_interior })
    }
}

impl PublishedRegionConnectivity<'_> {
    /// @brief 同次包覆和逐盘命中。保留原号、接触强弱和各边两侧的实际分量。
    /// @pre 与 classify_disks 同域，outer 含调用方控制。
    /// @post 结果借用本目录。零径仅定位圆心。取消、容量或核验失败不交付部分结果。
    /// @complexity H 次实际单调片命中，另用 O(H log(H+1)) 次排序与核销及线性暂存。
    /// @thread_safety 同步只读，工作区不跨调用复用。
    pub fn trace_disks(
        &self, disks:&[Disk], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionDiskTrace<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = disks::budget_for(self,disks,cancel,outer,WORKING_SET_LIMIT,Query::Trace)?;
        let (placements,hits) = disks::execute_for(self,disks,cancel,&ledger,Query::Trace,|| {})?;
        Ok(RegionDiskTrace { placements,hits })
    }
}
