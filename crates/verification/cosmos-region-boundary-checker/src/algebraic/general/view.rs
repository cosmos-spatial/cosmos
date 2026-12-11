use super::numbers::ValueRef;
use crate::algebraic::AlgebraicBoundaryPiece;
use cosmos_intersection::{ArcDirection,RationalInputLimbs};
use cosmos_numeric::IntegerSign;

/// 规范有理系数的符号和小端 32 位幅值。分母严格正，幅值借自结果。
#[derive(Clone,Copy)]
pub struct AlgebraicRationalView<'a>(pub(super) RationalInputLimbs<'a>);

impl<'a> AlgebraicRationalView<'a> {
    pub fn sign(self) -> i8 {
        match self.0.sign { IntegerSign::Negative => -1, IntegerSign::Zero => 0, IntegerSign::Positive => 1 }
    }

    pub fn numerator_limbs(self) -> &'a [u32] { self.0.numerator }
    pub fn denominator_limbs(self) -> &'a [u32] { self.0.denominator }
}

/// 精确标量 (A+B√Δ)/D 的四个局部系数表。
#[derive(Clone,Copy)]
pub enum AlgebraicScalarPart {
    Constant,
    Weight,
    Radicand,
    Denominator,
}

/// 固定真实正根分支的精确标量。外层平方根取非负实根，D 的真值严格为正。
/// 每个系数掩码指明对应有理源根的乘积。根间可以相关。
#[derive(Clone,Copy)]
pub struct AlgebraicScalarView<'a>(pub(super) ValueRef<'a>);

impl<'a> AlgebraicScalarView<'a> {
    pub fn source_root_count(self) -> usize { self.0.root_count() }

    pub fn source_radicand(self, root: usize) -> Option<AlgebraicRationalView<'a>> {
        self.0.root(root).ok().map(AlgebraicRationalView)
    }

    pub fn coefficient(self, part: AlgebraicScalarPart, mask: usize) -> Option<AlgebraicRationalView<'a>> {
        let part = match part {
            AlgebraicScalarPart::Constant => 0,
            AlgebraicScalarPart::Weight => 1,
            AlgebraicScalarPart::Radicand => 2,
            AlgebraicScalarPart::Denominator => 3,
        };
        self.0.coefficient(part,mask).ok().map(AlgebraicRationalView)
    }
}

/// 以 ax+by=c 表达有向线段的载线。两端点按实际方向排列。
#[derive(Clone,Copy)]
pub struct AlgebraicSegmentView<'a> {
    pub normal: [AlgebraicScalarView<'a>;2],
    pub offset: AlgebraicScalarView<'a>,
    pub endpoints: [[AlgebraicScalarView<'a>;2];2],
}

/// 精确圆心、半径和端点以纳米计，半径平方以平方纳米计。
#[derive(Clone,Copy)]
pub struct AlgebraicArcView<'a> {
    pub center: [AlgebraicScalarView<'a>;2],
    pub radius_squared: AlgebraicScalarView<'a>,
    pub radius: AlgebraicScalarView<'a>,
    pub endpoints: [[AlgebraicScalarView<'a>;2];2],
    pub direction: ArcDirection,
}

/// 可完整阅读的边界片段。紧凑值可独立按值持有，一般值的幅值借自区域。
#[non_exhaustive]
#[derive(Clone,Copy)]
pub enum AlgebraicBoundaryPieceView<'a> {
    Compact(AlgebraicBoundaryPiece),
    Segment(AlgebraicSegmentView<'a>),
    Arc(AlgebraicArcView<'a>),
}
