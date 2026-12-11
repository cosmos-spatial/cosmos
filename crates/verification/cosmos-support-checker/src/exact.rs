use cosmos_intersection::{
    CanonicalCarrier, FragmentIntersectionPoint, PointInput, QuadraticInputLimbs, RationalCircleInput,
    RationalInputLimbs, RationalLineInput,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef};

/// 规范有理数的只读幅值，单位沿原轮廓。两个幅值按小端 32 位 limb 存放。
#[derive(Clone, Copy)]
pub struct SupportRational<'a> {
    pub(crate) sign: IntegerSign,
    pub(crate) numerator: &'a [u32],
    pub(crate) denominator: &'a [u32],
}

impl<'a> SupportRational<'a> {
    pub fn sign(self) -> IntegerSign { self.sign }
    pub fn numerator_limbs(self) -> &'a [u32] { self.numerator }
    pub fn denominator_limbs(self) -> &'a [u32] { self.denominator }

    pub(crate) fn from_ref(value: &'a RationalRef<'_, '_>) -> Self {
        Self {
            sign: value.numerator().sign(),
            numerator: value.numerator().magnitude().limbs(),
            denominator: value.denominator().limbs(),
        }
    }
}

impl<'a> From<SupportRational<'a>> for RationalInputLimbs<'a> {
    fn from(value: SupportRational<'a>) -> Self {
        Self { sign: value.sign, numerator: value.numerator, denominator: value.denominator }
    }
}

/// 精确坐标 a 或 a±√b。可选根项以分支和规范有理根内数表示。
#[derive(Clone, Copy)]
pub struct SupportCoordinate<'a> {
    pub(crate) center: SupportRational<'a>,
    pub(crate) radical: Option<(QuadraticBranch, SupportRational<'a>)>,
}

impl<'a> SupportCoordinate<'a> {
    pub fn center(self) -> SupportRational<'a> { self.center }
    pub fn radical(self) -> Option<(QuadraticBranch, SupportRational<'a>)> { self.radical }
}

impl<'a> From<SupportCoordinate<'a>> for QuadraticInputLimbs<'a> {
    fn from(value: SupportCoordinate<'a>) -> Self {
        Self { center: value.center.into(), radical: value.radical.map(|(branch, b)| (branch, b.into())) }
    }
}

/// 同一平面内的精确坐标。
#[derive(Clone, Copy)]
pub struct SupportPoint<'a>(pub [SupportCoordinate<'a>; 2]);

impl<'a> SupportPoint<'a> {
    pub(crate) fn from_input(point: PointInput<'a, '_, '_>) -> Self {
        Self([point.x, point.y].map(|value| SupportCoordinate {
            center: SupportRational::from_ref(value.center()),
            radical: value.radicand().map(|b| {
                let branch = match value.sign() {
                    IntegerSign::Negative => QuadraticBranch::Negative,
                    _ => QuadraticBranch::Positive,
                };
                (branch, SupportRational::from_ref(b))
            }),
        }))
    }

    /// 重借排列中的真实精确点，保持有理部分及平方根分支。
    pub fn from_intersection(point: &FragmentIntersectionPoint<'a, 'a, 'a, 'a, 'a>) -> Self {
        let coordinates = match point {
            FragmentIntersectionPoint::Input(point) => return Self::from_input(*point),
            FragmentIntersectionPoint::Constructed(point) => [point.x(), point.y()].map(|value| {
                let (center, radical) = value.components();
                SupportCoordinate {
                    center: SupportRational::from_ref(center),
                    radical: radical.map(|(branch, b)| (branch, SupportRational::from_ref(b))),
                }
            }),
        };
        Self(coordinates)
    }
}

/// 规范闭片段的真实载体。有理系数的单位与方程沿原输入。
#[derive(Clone, Copy)]
pub enum SupportCarrier<'a> {
    /// 直线 ax + by + c = 0。
    Line { a: SupportRational<'a>, b: SupportRational<'a>, c: SupportRational<'a> },
    /// 圆 (x-h)² + (y-k)² = radius_squared。
    Circle { h: SupportRational<'a>, k: SupportRational<'a>, radius_squared: SupportRational<'a> },
}

impl<'a> From<CanonicalCarrier<'a, '_, '_>> for SupportCarrier<'a> {
    fn from(value: CanonicalCarrier<'a, '_, '_>) -> Self {
        let part = SupportRational::from_ref;
        match value {
            CanonicalCarrier::Line(RationalLineInput { a, b, c }) =>
                Self::Line { a: part(a), b: part(b), c: part(c) },
            CanonicalCarrier::Circle(RationalCircleInput { h, k, radius_squared }) =>
                Self::Circle { h: part(h), k: part(k), radius_squared: part(radius_squared) },
        }
    }
}
