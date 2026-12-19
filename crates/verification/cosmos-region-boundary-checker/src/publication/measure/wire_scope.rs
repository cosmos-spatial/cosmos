/// 按位置筛选原轮廓。计长检查开部，连续区间还检查接点。编号取自本次分段所绑定的连通目录。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireLengthScope {
    /// 所有经过，同向或反向重走各计一次。
    All,
    /// 全部开材料内部。
    Interior,
    /// 真实材料边界。仅有孤点接触时该处的长度为零。
    Boundary,
    /// 全部补集，包括孔。
    Complement,
    /// 闭材料，包括内部和边界。
    Material,
    /// 指定开内部，不含边界。
    InteriorComponent(usize),
    /// 指定闭材料分量，包括其边界。
    ClosedComponent(usize),
    /// 指定补集分量。0 为无界外部，正号为孔。
    ComplementComponent(usize),
}

use crate::{PublishedRegionConnectivity, RegionComponentLocation as Hit};

impl WireLengthScope {
    pub(crate) fn valid(self, index: &PublishedRegionConnectivity<'_>) -> bool {
        self.valid_counts(index.interior_count(), index.closed_count(), index.hole_count())
    }

    pub(in crate::publication) fn valid_counts(self, interiors: usize, closed: usize, holes: usize) -> bool {
        match self {
            Self::InteriorComponent(id) => id < interiors,
            Self::ClosedComponent(id) => id < closed,
            // 0 始终是无界外部，即使材料为空。
            Self::ComplementComponent(id) => id <= holes,
            _ => true,
        }
    }

    pub(crate) fn includes(self, location: Hit<'_>) -> bool {
        match self {
            Self::All => true,
            Self::Interior => matches!(location, Hit::Interior { .. }),
            Self::Boundary => matches!(location, Hit::Boundary { .. }),
            Self::Complement => matches!(location, Hit::Complement { .. }),
            Self::Material => matches!(location, Hit::Interior { .. } | Hit::Boundary { .. }),
            Self::InteriorComponent(id) => matches!(location, Hit::Interior { interior, .. } if interior == id),
            Self::ClosedComponent(id) => matches!(location,
                Hit::Interior { closed, .. } | Hit::Boundary { closed, .. } if closed == id),
            Self::ComplementComponent(id) => matches!(location, Hit::Complement { complement } if complement == id),
        }
    }
}
