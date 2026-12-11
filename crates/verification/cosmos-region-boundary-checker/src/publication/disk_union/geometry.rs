use crate::Disk;
use cosmos_intersection::{ArcDirection, FragmentInputLimbs, QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::IntegerSign;

#[derive(Clone, Copy)]
pub(super) struct Dyadic {
    sign: IntegerSign,
    numerator: [u32; 2],
    denominator: [u32; 1],
}

impl Dyadic {
    /// 圆心、平方半径与半圆锚点的分母至多为 4，分子幅值在 u64 内。
    pub(super) fn new(negative: bool, mut magnitude: u64, mut denominator: u32) -> Self {
        while denominator > 1 && magnitude % 2 == 0 {
            magnitude /= 2;
            denominator /= 2;
        }
        let sign = if magnitude == 0 { IntegerSign::Zero } else if negative {
            IntegerSign::Negative
        } else {
            IntegerSign::Positive
        };
        Self { sign, numerator: [magnitude as u32, (magnitude >> 32) as u32], denominator: [denominator] }
    }

    fn signed(value: i64, denominator: u32) -> Self {
        Self::new(value < 0, value.unsigned_abs(), denominator)
    }

    pub(super) fn limbs(&self) -> RationalInputLimbs<'_> {
        let len = self.numerator.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
        RationalInputLimbs { sign: self.sign, numerator: &self.numerator[..len], denominator: &self.denominator }
    }

    pub(super) fn axis(&self) -> QuadraticInputLimbs<'_> {
        QuadraticInputLimbs { center: self.limbs(), radical: None }
    }
}

pub(super) fn center(disk: Disk) -> [i64; 2] {
    [i64::from(disk.center.x()), i64::from(disk.center.y())]
}

pub(super) fn carrier(disk: Disk) -> [Dyadic; 3] {
    let [x, y] = center(disk);
    let diameter = u64::from(disk.diameter_nm);
    [Dyadic::signed(x, 1), Dyadic::signed(y, 1), Dyadic::new(false, diameter * diameter, 4)]
}

/// 两个规范锚点以双倍坐标表示，西极到东极的逆时针半圆经过圆心下方。
pub(super) fn anchor(disk: Disk, side: usize) -> [i64; 2] {
    let [x, y] = center(disk);
    let diameter = i64::from(disk.diameter_nm);
    [2 * x + if side == 0 { -diameter } else { diameter }, 2 * y]
}

pub(super) fn anchor_terms(disk: Disk, side: usize) -> [Dyadic; 2] {
    anchor(disk, side).map(|value| Dyadic::signed(value, 2))
}

pub(super) struct DiskGeometry {
    coefficients: [Dyadic; 3],
    points: [[Dyadic; 2]; 2],
}

impl DiskGeometry {
    pub(super) fn new(disk: Disk) -> Self {
        Self { coefficients: carrier(disk), points: [0, 1].map(|side| anchor_terms(disk, side)) }
    }

    pub(super) fn half(&self, from: usize) -> FragmentInputLimbs<'_> {
        FragmentInputLimbs {
            coefficients: self.coefficients.each_ref().map(Dyadic::limbs),
            endpoints: [from, 1 - from].map(|i| self.points[i].each_ref().map(Dyadic::axis)),
            arc_direction: Some(ArcDirection::Counterclockwise),
        }
    }
}
