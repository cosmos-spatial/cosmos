use crate::{CancellationToken, Region, Result, WireSet};
use cosmos_region_boundary_checker::{PublishedRegion, PublishedRegionParts, split_published_region};
use core::mem::size_of;

pub use cosmos_region_boundary_checker::PublishedRegionPart as RegionPart;

/// 自持的精确分件目录。每件可借读其规范边界、孔和分量，或单独提取。
pub struct RegionParts(pub(crate) PublishedRegionParts);

impl RegionParts {
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }

    /// 读取一件的稳定几何和面号。几何编号仅在当前件内解释。
    pub fn part(&self, index: usize) -> Option<RegionPart<'_>> { self.0.part(index) }

    /// 取得一件独立的常规 Region。仅复制该件的精确规范记录，结果可继续布尔运算。
    pub fn extract(&self, index: usize) -> Result<Region> {
        self.extract_with_cancel(index, CancellationToken::empty())
    }

    /// 可取消的单件提取，越界返回 ResultIndexOutOfRange。
    pub fn extract_with_cancel(&self, index: usize, cancel: CancellationToken<'_>) -> Result<Region> {
        let fixed = size_of::<([&Self; 2], [CancellationToken<'_>; 2], [usize; 3],
            [Result<Region>; 2], [Result<PublishedRegion>; 2])>() as u64;
        self.0.extract(index, cancel, fixed).map(Region)
    }
}

impl Region {
    /// 按有限闭支撑分割材料，返回每个剩余连通开面的闭包。
    /// 悬线及两侧同面的桥不增加件数，真正的内部共缝在两件上方向相反。
    pub fn split_by_wire(&self, wire: &WireSet) -> Result<RegionParts> {
        self.split_by_wire_with_cancel(wire, CancellationToken::empty())
    }

    /// 可取消的分割。结果包含全部成品，输入可先于输出释放。
    pub fn split_by_wire_with_cancel(&self, wire: &WireSet, cancel: CancellationToken<'_>) -> Result<RegionParts> {
        let fixed = size_of::<([&Self; 2], [&WireSet; 2], [CancellationToken<'_>; 2],
            [Result<RegionParts>; 2], [Result<PublishedRegionParts>; 2])>() as u64;
        split_published_region(&self.0, &wire.0, cancel, fixed).map(RegionParts)
    }
}
