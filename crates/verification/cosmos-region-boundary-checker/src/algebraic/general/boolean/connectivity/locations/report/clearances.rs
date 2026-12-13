//! 同一连通目录下移交逐原边的有界间距、整项位置及首尾点表。
use super::*;
use super::super::{
    RegionRoundSegmentPlacements, RegionRoundSupportClearances, RoundSegmentPlacement,
    RoundSupportBoundaryClearance, disk_hits, nearby, stroke_result,
};
use crate::segment_profile::RoundSupport;

/// 只保存已核的分量目录、端点归属、整项分类和原片命中，借读仅随本报告存活。
pub struct PublishedRoundBoundaryReport {
    endpoints: PublishedRegionLocationReport,
    kinds: Option<SharedBuffer<u32>>,
    hits: Option<SharedBuffer<u32>>,
    limit_nm: u32,
}

impl PublishedRoundBoundaryReport {
    pub fn len(&self) -> usize { self.endpoints.len()/2 }
    pub fn is_empty(&self) -> bool { self.endpoints.is_empty() }
    pub fn limit_nm(&self) -> u32 { self.limit_nm }
    pub fn endpoints(&self) -> &PublishedRegionLocationReport { &self.endpoints }

    /// O(1) 取得整项位置。空目标的正宽项为分离，零径项为空。
    pub fn placement(&self, i: usize) -> Option<RoundSegmentPlacement> {
        stroke_result::placement_at(&self.kinds, i)
    }

    /// O(1) 查询当前行长，空目标无需命中存储。
    pub fn hit_count(&self, i: usize) -> Option<usize> {
        disk_hits::count(self.len(), self.hits.as_ref().map(|v| v.as_slice()), i)
    }

    /// O(1) 按原序项号、行内序号读取。两侧分量只从同一份原片目录取得。
    pub fn hit(&self, i: usize, k: usize) -> Option<RoundSupportBoundaryClearance> {
        nearby::hit_at(self.len(), self.hits.as_ref(), i, k, |p| self.endpoints.piece(p))
    }

    /// 仅供库内登记目录、端点、分类、命中表及各自控制。不存在的申请保持空段。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 8]> {
        let ranges = |v: &Option<SharedBuffer<u32>>| match v {
            Some(words) => words.borrowed_allocation_ranges(),
            None => Ok([[0; 2]; 2]),
        };
        let [a,b,c,d] = self.endpoints.borrowed_allocation_ranges()?;
        let [e,f] = ranges(&self.kinds)?;
        let [g,h] = ranges(&self.hits)?;
        Ok([a,b,c,d,e,f,g,h])
    }
}

/// @brief 取得同一目标和整批异宽材料的整项位置、参考端点和限值内全部原片。
/// @pre outer 已扣除原目标、有效支撑和取消状态。限值为整纳米，含等号，允许零。
/// @post 每项按原片号递增，重复支撑原序保留。零径仍核支撑并定位。空批仍交付目标目录。
/// @complexity 一次单侧连通和一次批量限距。另计实际闭盒候选、阈值二分、命中排序、
/// 端点定位及精确位长，稠密可二次。移交不复制数据。
/// @thread_safety 同步只读，任一步取消或失败均不交付任何表。
pub fn published_round_boundary_report(
    input: Input<'_>, items: &[RoundSupport], limit_nm: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedRoundBoundaryReport> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let control = size_of::<(
        [Input<'_>; 3], [&[RoundSupport]; 4], [CancellationToken<'_>; 4], [usize; 16],
        [Result<PublishedRegionConnectivity<'_>>; 3], [Result<RegionRoundSupportClearances<'_>>; 3],
        [RegionRoundSegmentPlacements<'_>; 3], [RegionComponentLocations<'_>; 3],
        [PublishedRegionLocationReport; 3], [Result<PublishedRoundBoundaryReport>; 3],
        [Option<SharedBuffer<u32>>; 8],
    )>() as u64;
    let fixed = outer.checked_add(control).ok_or_else(capacity_error)?;
    let with_items = fixed.checked_add(size_of_val(items) as u64).ok_or_else(capacity_error)?;
    let index = published_region_connectivity(input, cancel, with_items)?;
    // 限距账接计有效支撑、原材料、目录本体和实际申请。只能对上面这份目录查询。
    let verified = index.round_support_boundary_clearances(items, limit_nm, cancel, fixed)?;
    let (RegionRoundSegmentPlacements { endpoints, kinds }, hits) = verified.into_parts();
    let RegionComponentLocations { count, words: rows, .. } = endpoints;
    let endpoints = PublishedRegionLocationReport {
        counts: index.counts, pieces: index.piece_count(), count, index: index.words, rows,
    };
    let report = PublishedRoundBoundaryReport { endpoints, kinds, hits, limit_nm };
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(report)
}
