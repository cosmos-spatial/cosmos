use super::{AlgebraicOperands,AlgebraicRegion,CancellationToken,Result};
use cosmos_region_boundary_checker::{MaterialBooleanOperation,AlgebraicOperands as PublishedOperands,
    boolean_algebraic_regions};
use core::mem::size_of;

impl AlgebraicRegion {
    /// 求两个已发布材料的二维正则并集，至少一个操作数为代数区域。
    pub fn unite<'a>(operands:impl Into<AlgebraicOperands<'a>>)->Result<Self> {
        Self::unite_with_cancel(operands,CancellationToken::empty())
    }

    /// 可取消的二维正则并集。
    pub fn unite_with_cancel<'a>(operands:impl Into<AlgebraicOperands<'a>>,cancel:CancellationToken<'_>)->Result<Self> {
        apply(operands.into(),MaterialBooleanOperation::Union,cancel)
    }

    /// 求二维正则交集。仅共点、共边的材料交集为空。
    pub fn intersect<'a>(operands:impl Into<AlgebraicOperands<'a>>)->Result<Self> {
        Self::intersect_with_cancel(operands,CancellationToken::empty())
    }

    /// 可取消的二维正则交集。
    pub fn intersect_with_cancel<'a>(operands:impl Into<AlgebraicOperands<'a>>,cancel:CancellationToken<'_>)->Result<Self> {
        apply(operands.into(),MaterialBooleanOperation::Intersection,cancel)
    }

    /// 求有序二维正则差集，取左侧材料去除右侧内部覆盖后的正则闭包。
    pub fn difference<'a>(operands:impl Into<AlgebraicOperands<'a>>)->Result<Self> {
        Self::difference_with_cancel(operands,CancellationToken::empty())
    }

    /// 可取消的有序二维正则差集。
    pub fn difference_with_cancel<'a>(operands:impl Into<AlgebraicOperands<'a>>,cancel:CancellationToken<'_>)->Result<Self> {
        apply(operands.into(),MaterialBooleanOperation::Difference,cancel)
    }

    /// 求二维正则对称差，取恰属一侧的开材料面并形成闭包。
    pub fn symmetric_difference<'a>(operands:impl Into<AlgebraicOperands<'a>>)->Result<Self> {
        Self::symmetric_difference_with_cancel(operands,CancellationToken::empty())
    }

    /// 可取消的二维正则对称差。
    pub fn symmetric_difference_with_cancel<'a>(operands:impl Into<AlgebraicOperands<'a>>,cancel:CancellationToken<'_>)->Result<Self> {
        apply(operands.into(),MaterialBooleanOperation::SymmetricDifference,cancel)
    }
}

fn apply(operands:AlgebraicOperands<'_>,op:MaterialBooleanOperation,cancel:CancellationToken<'_>)->Result<AlgebraicRegion> {
    let control=size_of::<(
        [AlgebraicOperands<'_>;3],[PublishedOperands<'_>;3],[Result<AlgebraicRegion>;3],
        [CancellationToken<'_>;4],[MaterialBooleanOperation;4],
    )>() as u64;
    let published=operands.published();
    boolean_algebraic_regions(published,op,cancel,control).map(AlgebraicRegion)
}

impl<'a> AlgebraicOperands<'a> {
    /// 两种交集按相同顺序借用实际发布对象，不变更角色、所有者或生存期。
    pub(super) fn published(self) -> PublishedOperands<'a> {
        match self {
            Self::Both(a,b) => PublishedOperands::Both(&a.0,&b.0),
            Self::LegacyLeft(a,b) => PublishedOperands::LegacyLeft(&a.0,&b.0),
            Self::LegacyRight(a,b) => PublishedOperands::LegacyRight(&a.0,&b.0),
        }
    }
}
