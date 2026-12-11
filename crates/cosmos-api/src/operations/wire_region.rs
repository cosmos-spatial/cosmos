use crate::{CancellationToken, Region, Result, WireIntersection, WireSet};
use cosmos_region_boundary_checker::{
    boundary_support_published_region_with_outer_control, clip_published_wire, intersect_published_wire_region_ordinary,
};
use cosmos_support_checker::{PublishedOrdinarySupportIntersection, PublishedSupport};
use core::mem::size_of;

impl Region {
    /// 提取完整拓扑边界。外缘和孔壁保留真实解析载体、闭游走和方向来源。
    /// 输出自持，可以在区域释放后继续参加精确一维运算。
    pub fn boundary(&self) -> Result<WireSet> {
        self.boundary_with_cancel(CancellationToken::empty())
    }

    /// 可取消的边界提取。空区域返回空支撑，共点分量在同一精确点连接。
    pub fn boundary_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<WireSet> {
        let control = size_of::<(
            [&Self; 2], [CancellationToken<'_>; 2], [Result<WireSet>; 2], [Result<PublishedSupport>; 2], u64,
        )>() as u64;
        boundary_support_published_region_with_outer_control(&self.0, cancel, control).map(WireSet)
    }
}

impl WireSet {
    /// 在同坐标系的闭材料内裁剪支撑，保留非零开曲段的闭包，包括沿边界重合的曲段。
    /// 保留解析弧和精确切口，点接触不进入一维正则交。
    pub fn intersect_region(&self, region: &Region) -> Result<Self> {
        self.intersect_region_with_cancel(region, CancellationToken::empty())
    }

    /// 可取消的一维正则交，暂存归还后才观察最终取消并移交自持支撑。
    pub fn intersect_region_with_cancel(&self, region: &Region, cancel: CancellationToken<'_>) -> Result<Self> {
        self.clip_region(region, cancel, false)
    }

    /// 从支撑扣除同坐标系的闭材料，取剩余开曲段的闭包。
    /// 切口保留闭端点，零维接触不割断线路。沿材料边界重合的非零开曲段被扣除。
    pub fn difference_region(&self, region: &Region) -> Result<Self> {
        self.difference_region_with_cancel(region, CancellationToken::empty())
    }

    /// 可取消的一维正则差。结果来源指本次派生的开放片段，可脱离输入继续读用。
    pub fn difference_region_with_cancel(&self, region: &Region, cancel: CancellationToken<'_>) -> Result<Self> {
        self.clip_region(region, cancel, true)
    }

    /// 求闭支撑与同坐标系闭材料的普通交，保留共曲段和共曲段覆盖之外的孤立点。
    pub fn intersect_region_ordinary(&self, region: &Region) -> Result<WireIntersection> {
        self.intersect_region_ordinary_with_cancel(region, CancellationToken::empty())
    }

    /// 可取消的普通交。一次精确混合排列支持空集、有孔或多分量区域、解析曲段及实二次端点。
    /// 两个结果同账，在全部暂存归还及最终取消观察后一次移交。
    pub fn intersect_region_ordinary_with_cancel(
        &self, region: &Region, cancel: CancellationToken<'_>,
    ) -> Result<WireIntersection> {
        let control = size_of::<(
            [&Self; 2], [&Region; 2], [CancellationToken<'_>; 2],
            [Result<WireIntersection>; 2], [Result<PublishedOrdinarySupportIntersection>; 2], u64,
        )>() as u64;
        intersect_published_wire_region_ordinary(&self.0, &region.0, cancel, control).map(WireIntersection::from_published)
    }

    fn clip_region(&self, region: &Region, cancel: CancellationToken<'_>, outside: bool) -> Result<Self> {
        let control = size_of::<(
            [&Self; 3], [&Region; 3], [CancellationToken<'_>; 3],
            [Result<Self>; 3], [Result<PublishedSupport>; 2], [bool; 2], u64,
        )>() as u64;
        clip_published_wire(&self.0, &region.0, outside, cancel, control).map(Self)
    }
}
