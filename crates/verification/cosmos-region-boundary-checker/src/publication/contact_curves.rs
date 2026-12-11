use super::{PublishedRegionGeometry, RegionPoint, payload::Directory};
use crate::error::observe;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::FragmentInputLimbs;
use cosmos_memory::SharedBuffer;

/// 经独立检查的普通交接触曲段报告，独占几何与目录的发布载荷。
/// 曲段编号仅用于本报告。原区域、排列和工作区可先释放。
pub struct PublishedContactCurves {
    words: SharedBuffer<u32>,
    count: usize,
}

impl PublishedContactCurves {
    pub(super) fn new(words: SharedBuffer<u32>, count: usize) -> Self {
        Self { words, count }
    }

    pub fn curve_count(&self) -> usize { self.count }

    /// 返回已发布载荷与拥有者的完整受控借用费用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        self.words.allocation_bytes().checked_add(core::mem::size_of::<Self>() as u64)
            .ok_or_else(crate::error::capacity_error)
    }
    /// 同步调用计量实际冻结载荷及共享控制区间。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.borrowed_allocation_ranges()
    }

    /// O(1) 借出闭片段的几何和端点。越界返回 `None`。
    pub fn curve(&self, index: usize) -> Option<PublishedContactCurve<'_>> {
        read_curve(&Directory { count: self.count, words: self.words.as_slice() }, index).ok()
    }

    /// O(1) 借出与普通闭片段求交入口兼容的完整幅值，无分配。
    /// 取消优先于编号检查，越界返回 `ResultIndexOutOfRange`。
    pub fn edge_input(&self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'_>> {
        observe(cancel)?;
        if index >= self.count {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let curve = read_curve(&Directory { count: self.count, words: self.words.as_slice() }, index)?;
        Ok(curve.geometry.fragment_input(curve.endpoints))
    }

    #[cfg(test)]
    pub(crate) fn allocation_bytes(&self) -> u64 { self.words.allocation_bytes() }
}

/// 两个真实事件端点与解析载体定义闭片段。直线按点字典序，圆弧沿逆时针。
pub struct PublishedContactCurve<'a> {
    pub geometry: PublishedRegionGeometry<'a>,
    pub endpoints: [RegionPoint<'a>; 2],
}

/// 独检与发布读取共享同一有界解码，逐条消耗全部记录区间。
pub(super) fn read_curve<'a>(directory: &Directory<'a>, index: usize) -> Result<PublishedContactCurve<'a>> {
    let mut record = directory.record(index)?;
    let geometry = record.geometry()?;
    let endpoints = [record.point()?, record.point()?];
    record.finish()?;
    Ok(PublishedContactCurve { geometry, endpoints })
}
