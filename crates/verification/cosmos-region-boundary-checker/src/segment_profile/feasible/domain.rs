//! 只借用已验的可行集或窗口。全域和裁剪域用同一组下标读取规则。

use super::{FeasibleInterval, FeasibleParameters, FeasibleWindow, window};
use super::super::{ClearanceMap, map::Path};
use crate::error::capacity_error;
use core::mem::size_of_val;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;

#[derive(Clone, Copy)]
pub enum Domain<'a, S: Path = [Point;2]> {
    Full(&'a FeasibleParameters<'a,S>),
    Window(&'a FeasibleWindow<'a,S>),
}

impl<'a,S: Path> Domain<'a,S> {
    pub(super) fn map(self) -> &'a ClearanceMap<S> {
        match self {
            Self::Full(set) => set.map,
            Self::Window(view) => view.original.map,
        }
    }

    pub(super) fn path(self) -> S { self.map().source() }

    pub(super) fn len(self) -> usize {
        match self {
            Self::Full(set) => set.len(),
            Self::Window(view) => view.len(),
        }
    }

    pub(super) fn get(self, i: usize) -> Option<FeasibleInterval<S::Parameter>> {
        match self {
            Self::Full(set) => set.get(i),
            Self::Window(view) => view.get(i),
        }
    }

    pub(super) fn borrowed(self, cancel: CancellationToken<'_>) -> Result<u64> {
        match self {
            Self::Full(set) => window::borrowed(set,cancel),
            Self::Window(view) => window::borrowed(view.original,cancel)?
                .checked_add(size_of_val(view) as u64).ok_or_else(capacity_error),
        }
    }
}
