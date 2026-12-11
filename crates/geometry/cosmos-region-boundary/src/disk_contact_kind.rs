use crate::RegionIntersectionDimension;

/// 两份正直径闭圆盘的关系。第一、第二均按原输入序号从小到大解释。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DiskContactKind {
    /// 圆盘仅共一个点，圆周外切。
    ExternalTangent,
    /// 圆周横交于两点，圆盘有面积交叠。
    Crossing,
    /// 第一圆盘含第二圆盘，圆周内切。
    FirstContainsSecondTangent,
    /// 第二圆盘含第一圆盘，圆周内切。
    SecondContainsFirstTangent,
    /// 第二圆盘完整位于第一圆盘的内部。
    FirstContainsSecond,
    /// 第一圆盘完整位于第二圆盘的内部。
    SecondContainsFirst,
    /// 两圆心及直径均相等。
    Coincident,
}

impl DiskContactKind {
    /// 两份闭圆盘的普通交维度。
    pub const fn dimension(self) -> RegionIntersectionDimension {
        match self {
            Self::ExternalTangent => RegionIntersectionDimension::Point,
            _ => RegionIntersectionDimension::Area,
        }
    }

    #[doc(hidden)]
    pub fn decode(code: u64) -> Option<Self> {
        use DiskContactKind::*;
        [ExternalTangent, Crossing, FirstContainsSecondTangent, SecondContainsFirstTangent,
            FirstContainsSecond, SecondContainsFirst, Coincident]
            .get(usize::try_from(code).ok()?).copied()
    }
}
