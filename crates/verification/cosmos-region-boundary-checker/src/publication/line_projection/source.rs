use super::{parts::Parts, point_source::Points};
use super::super::{PublishedRegion, PublishedRegionComponent};
use crate::error::{capacity_error, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::FragmentInputLimbs;
use cosmos_region_boundary::RegionComponentKind;
use cosmos_support_checker::PublishedSupport;
use core::mem::size_of_val;

#[derive(Clone, Copy)]
pub(super) enum Source<'a> {
    Region(&'a PublishedRegion, &'a PublishedRegionComponent<'a>),
    Wire(&'a PublishedSupport),
    Parts(&'a Parts<'a>),
    #[cfg(test)]
    FullRegion(&'a PublishedRegion),
}

impl<'a> Source<'a> {
    /// 冻结核验从原 Region 重新取得唯一外部目录，并绑定其实际成员切片。
    /// 不遍历孔或所有边。原 WireSet 直接以自身已发布边数和全边次序为依据。
    pub(super) fn verify_binding(self) -> Result<()> {
        if let Self::Parts(parts) = self { return parts.verify_binding(); }
        if let Self::Region(region, exterior) = self {
            let published = region.component(0).ok_or_else(rejected)?;
            require(published.kind == RegionComponentKind::Exterior
                && core::ptr::eq(published.members, exterior.members))?;
        }
        Ok(())
    }

    pub(super) fn count(self) -> usize {
        match self {
            Self::Region(_, exterior) => exterior.member_count(),
            Self::Wire(wire) => wire.edge_count(),
            Self::Parts(parts) => parts.total,
            #[cfg(test)]
            Self::FullRegion(region) => region.edge_count(),
        }
    }

    pub(super) fn edge_count(self) -> usize {
        match self {
            Self::Parts(parts) => parts.edges,
            _ => self.count(),
        }
    }

    pub(super) fn points(self) -> Points<'a> {
        match self {
            Self::Parts(parts) => parts.points,
            _ => Points::Empty,
        }
    }

    /// 只从绑定持有者读取所选真实闭边。核验时每条外边还要确认其实际右侧。
    pub(super) fn edge(self, index: usize, checked: bool, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'a>> {
        match self {
            Self::Region(region, exterior) => {
                let id = exterior.member(index).ok_or_else(rejected)?;
                if checked {
                    require(exterior.kind == RegionComponentKind::Exterior
                        && region.edge(id).ok_or_else(rejected)?.right_component == 0)?;
                }
                region.edge_input(id, cancel)
            }
            Self::Wire(wire) => wire.edge_input(index, cancel),
            Self::Parts(parts) => parts.edge(index, checked, cancel),
            #[cfg(test)]
            Self::FullRegion(region) => region.edge_input(index, cancel),
        }
    }

    pub(super) fn borrow(self) -> Result<(u64, [[usize; 2]; 3])> {
        let (bytes, words) = match self {
            Self::Parts(parts) => return parts.borrow(),
            Self::Region(region, _) => borrow_region(region),
            Self::Wire(wire) => Ok((wire.borrowed_bytes()?, wire.borrowed_word_addresses()?)),
            #[cfg(test)]
            Self::FullRegion(region) => borrow_region(region),
        }?;
        Ok((bytes, [words, [0; 2], [0; 2]]))
    }
}

fn borrow_region(region: &PublishedRegion) -> Result<(u64, [usize; 2])> {
    let words = region.payload().words;
    Ok((region.borrowed_bytes()?, span(words)?))
}

pub(super) fn span(words: &[u32]) -> Result<[usize; 2]> {
    let start = words.as_ptr() as usize;
    Ok([start, start.checked_add(size_of_val(words)).ok_or_else(capacity_error)?])
}
