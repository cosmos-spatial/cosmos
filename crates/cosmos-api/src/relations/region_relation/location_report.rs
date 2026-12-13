//! 独立持有本次材料的分量表和查询点原序结果，几何由调用方自行保管。
use crate::{CancellationToken, Point, RegionComponentLocation, RegionPieceComponents, RegionRef, Result};
use core::mem::size_of;
use cosmos_region_boundary_checker::{PublishedRegionLocationReport, published_region_location_report};

/// 一份材料的开分量、闭分量、孔和本次点位命中。局部编号只在本报告内解释。
/// 原区域、点数组和查询工作区均可释放。报告只有编号与归属，不保存坐标或几何。
pub struct RegionLocationReport(pub(crate) PublishedRegionLocationReport);

impl RegionLocationReport {
    /// 点数，含重复查询。
    pub fn len(&self) -> usize { self.0.len() }
    /// 只表示点数为零。空点批仍可读取原区域的分量和逐片目录。
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn piece_count(&self) -> usize { self.0.piece_count() }
    pub fn interior_count(&self) -> usize { self.0.interior_count() }
    pub fn closed_count(&self) -> usize { self.0.closed_count() }
    pub fn hole_count(&self) -> usize { self.0.hole_count() }

    /// 原普通区域按有向边编号，原代数区域按规范片编号。O(1) 读三列，越界返回 None。
    pub fn piece(&self, index: usize) -> Option<RegionPieceComponents> { self.0.piece(index) }

    /// 按输入点原序读取，越界返回 None。命中片号严格递增，借用至报告释放。
    pub fn get(&self, position: usize) -> Option<RegionComponentLocation<'_>> { self.0.get(position) }
}

/// @brief 一次确定材料连通性和全部 P0 点的精确归属，返回自持报告。
/// @pre 区域与点在同一坐标系内。空材料和空点批合法。
/// @post 点接触可以连接闭材料，不合并仅在一点相接的开分量。边界点保留全部命中片。
/// 孔内为补集，编号从 1 开始。无界外部编号为 0。容量、预算、取消或核验失败无部分交付。
/// @complexity 一次单侧排列及一次批量定位。另计实际候选、射线经过、命中及精确位长。
/// 深嵌套或稠密候选可达二次。移交两张表不复制数据。
/// @thread_safety 同步调用，输入只读，工作区私有。成功后不再依赖输入。
pub fn locate_region_components<'a>(
    region: impl Into<RegionRef<'a>>, points: &[Point],
) -> Result<RegionLocationReport> {
    locate_region_components_with_cancel(region, points, CancellationToken::empty())
}

/// 可取消的自持定位。入口、计算与最终交付均观察取消请求。
pub fn locate_region_components_with_cancel<'a>(
    region: impl Into<RegionRef<'a>>, points: &[Point], cancel: CancellationToken<'_>,
) -> Result<RegionLocationReport> {
    with_outer(region.into(), points, cancel, 0)
}

pub(crate) fn with_outer(
    region: RegionRef<'_>, points: &[Point], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionLocationReport> {
    let local = size_of::<(
        [RegionRef<'_>; 3], [&[Point]; 4], [CancellationToken<'_>; 3], [usize; 6],
        [Result<RegionLocationReport>; 3], [Result<PublishedRegionLocationReport>; 2],
    )>();
    let fixed = crate::bridge::with_control(outer, local)?;
    published_region_location_report(region.published(), points, cancel, fixed).map(RegionLocationReport)
}
