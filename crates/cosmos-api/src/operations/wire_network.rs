use crate::{CancellationToken, Region, RegionParts, Result, WireEdge, WirePoint, WireSet, WireSource, WireSubinterval};
use cosmos_region_boundary_checker::{
    PublishedRegion, PublishedRegionParts, PublishedWireNetwork, build_published_wire_network,
};
use core::mem::size_of;

pub use cosmos_region_boundary_checker::WireNetworkHalfEdge;

/// 自持的规范线网及真面。半边、来源和点号在同一线网中解释。
pub struct WireNetwork(pub(crate) PublishedWireNetwork);

// Bridge 从驻留中扣除的包装本体须与内核重计的发布本体一致。
const _: () = assert!(size_of::<WireNetwork>() == size_of::<PublishedWireNetwork>());

impl WireSet {
    /// 建立精确线网，保留原规范点、边、有向子区间、真实来源、悬线和回走记录。
    pub fn network(&self) -> Result<WireNetwork> {
        self.network_with_cancel(CancellationToken::empty())
    }

    /// 可取消的线网构造。计算圆极值不增加公开顶点。
    pub fn network_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<WireNetwork> {
        let fixed = size_of::<([&Self; 2], [CancellationToken<'_>; 2],
            [Result<WireNetwork>; 2], [Result<PublishedWireNetwork>; 2])>() as u64;
        build_published_wire_network(&self.0, cancel, fixed).map(WireNetwork)
    }
}

impl WireNetwork {
    pub fn point_count(&self) -> usize { self.0.support().point_count() }
    pub fn edge_count(&self) -> usize { self.0.support().edge_count() }
    pub fn source_count(&self) -> usize { self.0.support().source_count() }
    pub fn contour_count(&self) -> usize { self.0.support().contour_count() }
    pub fn half_edge_count(&self) -> usize { self.0.half_edge_count() }
    /// 面数包含唯一无界面 0。
    pub fn face_count(&self) -> usize { self.0.face_count() }
    pub fn bounded_face_count(&self) -> usize { self.0.bounded_face_count() }
    pub fn point(&self, index: usize) -> Option<WirePoint<'_>> { self.0.support().point(index) }
    pub fn edge(&self, index: usize) -> Option<WireEdge<'_>> { self.0.support().edge(index) }
    pub fn source(&self, index: usize) -> Option<WireSource> { self.0.support().source(index) }
    pub fn subinterval(&self, edge: usize, index: usize) -> Option<WireSubinterval<'_>> {
        self.0.support().subinterval(edge, index)
    }
    pub fn half_edge(&self, index: usize) -> Option<WireNetworkHalfEdge> { self.0.half_edge(index) }
    /// 以真实环序读取同一规范点的全部出半边。
    pub fn outgoing(&self, point: usize) -> Option<impl ExactSizeIterator<Item = usize> + '_> { self.0.outgoing(point) }

    /// 按当前线网的真面号直接取得一个有界面的独立闭包。只处理选定面的分界。
    /// 无界面 0 返回 ContractMismatch，真面号越界返回 ResultIndexOutOfRange。
    pub fn face_region(&self, face: usize) -> Result<Region> {
        self.face_region_with_cancel(face, CancellationToken::empty())
    }

    /// 可取消的单面提取。孔保留，同面桥不列为区域边界，结果可以脱离线网继续布尔。
    pub fn face_region_with_cancel(&self, face: usize, cancel: CancellationToken<'_>) -> Result<Region> {
        let fixed = size_of::<([&Self; 2], [CancellationToken<'_>; 2], [usize; 3],
            [Result<Region>; 2], [Result<PublishedRegion>; 2])>() as u64;
        self.0.face_region(face, cancel, fixed).map(Region)
    }

    /// 为每个有界真面形成一个自持分件。两重嵌套闭环得到环带和内盘两件。
    pub fn polygonize(&self) -> Result<RegionParts> {
        self.polygonize_with_cancel(CancellationToken::empty())
    }
    pub fn polygonize_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<RegionParts> {
        let fixed = size_of::<([&Self; 2], [CancellationToken<'_>; 2],
            [Result<RegionParts>; 2], [Result<PublishedRegionParts>; 2])>() as u64;
        self.0.polygonize(cancel, fixed).map(RegionParts)
    }

    /// 显式合并所有有界真面，消去它们的公共内缝。
    pub fn merge_bounded_faces(&self) -> Result<Region> {
        self.merge_bounded_faces_with_cancel(CancellationToken::empty())
    }
    pub fn merge_bounded_faces_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<Region> {
        let fixed = size_of::<([&Self; 2], [CancellationToken<'_>; 2],
            [Result<Region>; 2], [Result<PublishedRegion>; 2])>() as u64;
        self.0.merge_bounded_faces(cancel, fixed).map(Region)
    }
}
