//! 同次连通及批量定位交付。只保留两张已核表和计数，结果不持有任何输入引用。
mod clearances;
pub use clearances::{PublishedRoundBoundaryReport, published_round_boundary_report};
use super::{
    CancellationToken, ErrorStage, Input, Location, Point, PublishedRegionConnectivity,
    RegionComponentLocations, RegionPieceComponents, Result, SharedBuffer, capacity_error,
    location_at, observe_at,
};
use super::super::{piece_at, published_region_connectivity};
use core::mem::{size_of, size_of_val};

/// 只允许本模块把本次目录与它实际核验过的查询结果一并移入。
/// 编号在报告内解释，不能把原片号当作另一份材料或分量表的选择凭据。
pub struct PublishedRegionLocationReport {
    counts: [usize; 3],
    pieces: usize,
    count: usize,
    index: Option<SharedBuffer<u32>>,
    rows: Option<SharedBuffer<u32>>,
}

impl PublishedRegionLocationReport {
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }
    pub fn piece_count(&self) -> usize { self.pieces }
    pub fn interior_count(&self) -> usize { self.counts[0] }
    pub fn hole_count(&self) -> usize { self.counts[1] }
    pub fn closed_count(&self) -> usize { self.counts[2] }

    /// O(1) 读取同次报告的原片三列，无分配。越界返回 None。
    pub fn piece(&self, index: usize) -> Option<RegionPieceComponents> {
        piece_at(&self.index, index)
    }

    /// O(1) 按输入点原序读取。边界的命中片列只借用至报告释放。
    pub fn get(&self, position: usize) -> Option<Location<'_>> {
        location_at(&self.rows, self.count, position)
    }

    /// 仅供库内登记目录、点表和各自控制，释放后地址无效。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 4]> {
        let ranges = |v: &Option<SharedBuffer<u32>>| match v {
            Some(words) => words.borrowed_allocation_ranges(),
            None => Ok([[0; 2]; 2]),
        };
        let [a, b] = ranges(&self.index)?;
        let [c, d] = ranges(&self.rows)?;
        Ok([a, b, c, d])
    }
}

/// @brief 对同一份已核材料构造逐片连通目录及整批 P0 点的自持定位报告。
/// @pre 同一坐标系，outer 已除去输入材料、有效点切片及取消状态。
/// @post 空批也建立分量目录。空材料无目录，全部点在无界外部。任何失败均无部分报告。
/// @complexity 一次单侧排列加一次批量定位。按实际候选、射线经过、命中及位长计，
/// 密集或深嵌套可为二次。移交不复制点表或片表。
/// @thread_safety 同步只读，两个阶段各自独占执行账，第二阶段借用第一阶段的已核结果。
pub fn published_region_location_report(
    input: Input<'_>, points: &[Point], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedRegionLocationReport> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let control = size_of::<(
        [Input<'_>; 3], [&[Point]; 4], [CancellationToken<'_>; 4],
        [Result<PublishedRegionConnectivity<'_>>; 3], [Result<RegionComponentLocations<'_>>; 3],
        [Result<PublishedRegionLocationReport>; 3], [Option<SharedBuffer<u32>>; 4], [usize; 12],
    )>() as u64;
    let fixed = outer.checked_add(control).ok_or_else(capacity_error)?;
    // 第一阶段不读查询点，整份有效点切片仍然驻留。第二阶段由 locations::account
    // 直接重计这段点、材料、取消状态、连通目录本体及其物理分配。
    let with_points = fixed.checked_add(size_of_val(points) as u64).ok_or_else(capacity_error)?;
    let index = published_region_connectivity(input, cancel, with_points)?;
    let RegionComponentLocations { count, words: rows, .. } = index.locate_batch(points, cancel, fixed)?;
    // 两次发布均成功后只移出目录和点表，身份由上面的直接借用关系给定。
    let report = PublishedRegionLocationReport {
        counts: index.counts, pieces: index.piece_count(), count, index: index.words, rows,
    };
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(report)
}
