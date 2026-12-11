use core::mem::size_of;

use crate::{RawPoint32, RawPoint64};

/// 具体同质记录切片。Checker 直接访问 Rust 借用内的真实记录。
#[derive(Clone, Copy)]
pub enum PointBatch<'a> {
    I32(&'a [RawPoint32]),
    I64(&'a [RawPoint64]),
}

impl PointBatch<'_> {
    pub(crate) fn len(self) -> usize {
        match self {
            Self::I32(points) => points.len(),
            Self::I64(points) => points.len(),
        }
    }

    pub(crate) fn record_bytes(self) -> usize {
        match self {
            Self::I32(_) => size_of::<RawPoint32>(),
            Self::I64(_) => size_of::<RawPoint64>(),
        }
    }

    pub(crate) fn coordinates(self, index: usize) -> Option<(i64, i64)> {
        match self {
            Self::I32(points) => points
                .get(index)
                .map(|point| (i64::from(point.x()), i64::from(point.y()))),
            Self::I64(points) => points.get(index).map(|point| (point.x(), point.y())),
        }
    }
}
