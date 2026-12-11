use super::{OffsetNearestCoordinate, OffsetSquaredDistance, PublishedNearestPoints, total, witness::Witness};
use crate::error::observe;
use cosmos_foundation::{CancellationToken, Result};
use core::{cmp::Ordering, mem::size_of};

/// 自持的闭材料距离和有序实际见证。坐标以精确根式读取。
pub struct PublishedOffsetNearestPoints {
    pub(super) original: PublishedNearestPoints,
    pub(super) radii: [u32; 2],
    pub(super) witness: Witness,
}

/// 精确非负纳米长度，持有根式视图并可执行精确的整纳米阈值比较。
#[derive(Clone, Copy)]
pub struct OffsetDistanceNm<'a>(&'a PublishedOffsetNearestPoints);

impl PublishedOffsetNearestPoints {
    /// 自持源见证和平方距的真实共享申请。
    pub fn allocation_bytes(&self) -> u64 { self.original.allocation_bytes() }

    /// 单个非负源平方距。结果距离为零时，实际移位见证仍可借用该值。
    pub fn source_squared_distance(&self) -> super::super::super::super::AlgebraicScalarView<'_> {
        self.original.squared_distance()
    }

    pub fn left(&self) -> [OffsetNearestCoordinate<'_>; 2] { self.points(false) }
    pub fn right(&self) -> [OffsetNearestCoordinate<'_>; 2] { self.points(true) }

    pub fn squared_distance(&self) -> OffsetSquaredDistance<'_> {
        match self.witness {
            Witness::Separated => OffsetSquaredDistance::Offset {
                source_squared_distance: self.original.squared_distance(), radius_nm: total(self.radii),
            },
            _ => OffsetSquaredDistance::Zero,
        }
    }

    pub fn distance_nm(&self) -> OffsetDistanceNm<'_> { OffsetDistanceNm(self) }

    fn points(&self, right: bool) -> [OffsetNearestCoordinate<'_>; 2] {
        match self.witness {
            Witness::Separated => self.shifted(right),
            Witness::CommonRight => self.original.right().map(OffsetNearestCoordinate::Original),
            Witness::CommonLeftShifted => self.shifted(false),
        }
    }

    fn shifted(&self, right: bool) -> [OffsetNearestCoordinate<'_>; 2] {
        let a = self.original.left();
        let b = self.original.right();
        let (origin, toward) = if right { (b, a) } else { (a, b) };
        let radius_nm = self.radii[usize::from(right)];
        if radius_nm == 0 { return origin.map(OffsetNearestCoordinate::Original); }
        let source_squared_distance = self.original.squared_distance();
        core::array::from_fn(|axis| OffsetNearestCoordinate::Shifted {
            origin: origin[axis], toward: toward[axis], source_squared_distance, radius_nm,
        })
    }
}

impl OffsetDistanceNm<'_> {
    /// 与整纳米非负阈值作精确比较。
    pub fn compare_integer_nm(self, threshold: u64) -> Result<Ordering> {
        self.compare_integer_nm_with_cancel(threshold, CancellationToken::empty())
    }

    /// 可取消的整纳米阈值比较。使用源平方距与加上偏置半径后的阈值平方。
    pub fn compare_integer_nm_with_cancel(self, threshold: u64, cancel: CancellationToken<'_>) -> Result<Ordering> {
        self.compare_integer_nm_with_outer_control(threshold, cancel, 0)
    }

    /// 将上层仍活工作集与原有源平方距计量合并。
    pub fn compare_integer_nm_with_outer_control(
        self, threshold: u64, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<Ordering> {
        observe(cancel)?;
        match self.0.witness {
            Witness::Separated => {
                let inline = (size_of::<PublishedOffsetNearestPoints>() - size_of::<PublishedNearestPoints>()) as u64;
                self.0.original.distance_nm().compare_shifted(threshold, total(self.0.radii), cancel, inline, outer)
            }
            _ => Ok(0u64.cmp(&threshold)),
        }
    }
}
