use super::{AlgebraicRegion,Region};

/// 已发布二维材料的有序配对。也可直接传入对应的二元组。
pub enum AlgebraicOperands<'a> {
    Both(&'a AlgebraicRegion,&'a AlgebraicRegion),
    LegacyLeft(&'a Region,&'a AlgebraicRegion),
    LegacyRight(&'a AlgebraicRegion,&'a Region),
}

impl<'a> From<(&'a AlgebraicRegion,&'a AlgebraicRegion)> for AlgebraicOperands<'a> {
    fn from((a,b):(&'a AlgebraicRegion,&'a AlgebraicRegion))->Self {Self::Both(a,b)}
}

impl<'a> From<(&'a Region,&'a AlgebraicRegion)> for AlgebraicOperands<'a> {
    fn from((a,b):(&'a Region,&'a AlgebraicRegion))->Self {Self::LegacyLeft(a,b)}
}

impl<'a> From<(&'a AlgebraicRegion,&'a Region)> for AlgebraicOperands<'a> {
    fn from((a,b):(&'a AlgebraicRegion,&'a Region))->Self {Self::LegacyRight(a,b)}
}
