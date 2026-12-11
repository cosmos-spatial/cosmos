use crate::PublishedRegion;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::FragmentInputLimbs;

/// 通用索引读取同一冻结区域全边，或只读取原闭盒查询未覆盖的完整游走。
#[derive(Clone, Copy)]
pub(super) enum Edges<'a> {
    All(&'a PublishedRegion),
    Remaining(&'a PublishedRegion, &'a [usize]),
}

impl<'a> Edges<'a> {
    pub(super) fn len(self) -> usize {
        match self {
            Self::All(region) => region.edge_count(),
            Self::Remaining(_, indices) => indices.len(),
        }
    }

    pub(super) fn read(self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'a>> {
        match self {
            Self::All(region) => region.edge_input(index, cancel),
            Self::Remaining(region, indices) => region.edge_input(indices[index], cancel),
        }
    }
}
