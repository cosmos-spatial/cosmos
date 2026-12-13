//! 普通交中一维分项的完整来源。每一条闭边都参与投影，包含悬边和无邻面的弧。
use crate::{PublishedContactCurves, error::rejected};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::FragmentInputLimbs;
use cosmos_support_checker::PublishedSupport;

#[derive(Clone, Copy)]
pub(super) enum Curves<'a> {
    Empty,
    Contacts(&'a PublishedContactCurves),
    Wire(&'a PublishedSupport),
}

impl<'a> Curves<'a> {
    pub(super) fn count(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Contacts(c) => c.curve_count(),
            Self::Wire(w) => w.edge_count(),
        }
    }

    pub(super) fn borrow(self) -> Result<(u64, [usize; 2])> {
        match self {
            Self::Empty => Ok((0, [0; 2])),
            Self::Contacts(c) => Ok((c.borrowed_bytes()?, c.borrowed_allocation_ranges()?[0])),
            Self::Wire(w) => Ok((w.borrowed_bytes()?, w.borrowed_word_addresses()?)),
        }
    }

    pub(super) fn edge(self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'a>> {
        match self {
            Self::Empty => Err(rejected()),
            Self::Contacts(c) => c.edge_input(index, cancel),
            Self::Wire(w) => w.edge_input(index, cancel),
        }
    }
}
