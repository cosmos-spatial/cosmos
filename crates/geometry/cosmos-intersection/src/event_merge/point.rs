use super::point_geometry::PointGeometry;
use crate::{ExactPoint, FragmentIntersectionPoint, PointInput};

/// 点描述槽。可用 Default 预备。构造点直接借本批幅值，原始端点直接借输入。
/// 槽中的私有记录没有公开读取入口，只有成功的归并结果可发布点视图。
pub struct EventPointSlot<'o, 'a, 'n, 'd> {
    geometry: Option<PointGeometry<'o, 'a, 'n, 'd>>,
    pub(super) node: usize,
    pub(super) head: Option<usize>,
}

impl<'o, 'a, 'n, 'd> EventPointSlot<'o, 'a, 'n, 'd> {
    pub(super) fn original(point: PointInput<'a, 'n, 'd>) -> Self {
        Self {
            geometry: Some(PointGeometry::Original(point)),
            ..Self::default()
        }
    }

    pub(super) fn constructed(point: ExactPoint<'o>) -> Self {
        Self {
            geometry: Some(PointGeometry::Constructed(point)),
            ..Self::default()
        }
    }

    pub(super) fn geometry(&self) -> Option<FragmentIntersectionPoint<'_, 'o, 'a, 'n, 'd>> {
        self.geometry.as_ref().map(|geometry| match geometry {
            PointGeometry::Original(point) => FragmentIntersectionPoint::Input(*point),
            PointGeometry::Constructed(point) => FragmentIntersectionPoint::Constructed(point),
        })
    }
}

impl Default for EventPointSlot<'_, '_, '_, '_> {
    fn default() -> Self {
        Self {
            geometry: None,
            node: 0,
            head: None,
        }
    }
}
