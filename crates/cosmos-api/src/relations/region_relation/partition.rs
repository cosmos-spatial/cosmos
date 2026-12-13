use super::{CancellationToken, PublishedRegionRef, RegionRef, Result, size_of};
use crate::WireSet;
use cosmos_region_boundary_checker::{PublishedWirePartition, partition_wire_by_region};
pub use cosmos_region_boundary_checker::{WireBoundaryMatch, WireRegionSpan};

/// 绑定两份输入的精确线面分段，保留开部、端点三态及共边方向。
pub struct WireRegionPartition<'a> {
    wire: &'a WireSet,
    input: RegionRef<'a>,
    index: PublishedWirePartition<'a>,
}

impl<'a> WireRegionPartition<'a> {
    pub fn wire(&self) -> &'a WireSet { self.wire }
    pub fn region(&self) -> RegionRef<'a> { self.input }
    pub fn len(&self) -> usize { self.index.len() }
    pub fn is_empty(&self) -> bool { self.index.is_empty() }

    /// O(1) 按行读取。行先按线边编号、再按该边规范方向排列。
    pub fn get(&self, i: usize) -> Option<WireRegionSpan<'_>> { self.index.get(i) }

    /// O(1) 取得对应线边的连续行范围。线边号无效时返回 None。
    pub fn edge_range(&self, edge: usize) -> Option<core::ops::Range<usize>> {
        self.index.edge_range(edge)
    }
}

impl WireSet {
    /// @brief 按普通或代数闭材料分段，不丢弃外部、内部或边界上的线段与圆弧。
    /// @post 规范线边逐条覆盖。每行分别给出开部及闭端点的位置，允许解析辅助切口。
    /// @note 行所在线边可追溯多份来源子区间，行与原轮廓经过不保证一一对应。
    /// @complexity 一次共同排列，另按实际经过、原子及输出字长线性处理。
    pub fn partition_by_region<'a>(&'a self, input: impl Into<RegionRef<'a>>) -> Result<WireRegionPartition<'a>> {
        self.partition_by_region_with_cancel(input, CancellationToken::empty())
    }

    /// 可取消版。输入只读，失败时不交付部分曲段或编号。
    pub fn partition_by_region_with_cancel<'a>(
        &'a self, input: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
    ) -> Result<WireRegionPartition<'a>> {
        let input = input.into();
        let outer = size_of::<(
            [&WireSet; 4], [RegionRef<'_>; 5], [PublishedRegionRef<'_>; 3], [CancellationToken<'_>; 3],
            [Result<WireRegionPartition<'_>>; 4], [Result<PublishedWirePartition<'_>>; 2], u64,
        )>() as u64;
        let index = partition_wire_by_region(&self.0, input.published(), cancel, outer)?;
        Ok(WireRegionPartition { wire: self, input, index })
    }
}
