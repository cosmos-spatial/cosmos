use crate::{
    error::require,
    exact::{SupportCarrier, SupportCoordinate, SupportPoint, SupportRational},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    CanonicalCarrier, PointInput, RationalCircleInput, RationalLineInput, SupportPredicates,
    check_quadratic_input, check_rational_input,
};
use cosmos_numeric::{
    IntegerSign, NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef,
};
use core::cmp::Ordering;

/// 短期读借单个冻结数值。构造只借原幅值，全部解码和比较可顺序复用同一组工作槽。
pub(crate) struct Numbers<'w, 'c> {
    pub predicates: SupportPredicates<'w, 'c>,
    pub workspace: &'w mut [u32],
    pub capacity: &'c NaturalCapacity,
    pub scratch: &'c NaturalCapacity,
    pub cancel: CancellationToken<'c>,
}

/// 精确几何已通过带类型的来源借出。只持正确比较所需的暂存和取消状态。
pub(crate) struct ExactNumbers<'w, 'c> {
    pub predicates: SupportPredicates<'w, 'c>,
    pub cancel: CancellationToken<'c>,
}

impl Numbers<'_, '_> {
    pub(crate) fn rational<'a>(&mut self, value: SupportRational<'a>) -> Result<RationalRef<'a, 'a>> {
        check_rational_input(value.into(), self.workspace, self.capacity, self.scratch, self.cancel)
    }

    pub(crate) fn scalar<'a>(&mut self, value: SupportCoordinate<'a>) -> Result<Scalar<'a>> {
        let center = self.rational(value.center)?;
        let radical = value.radical.map(|(branch, b)| Ok((branch, self.rational(b)?))).transpose()?;
        Ok(Scalar { center, radical })
    }

    fn quadratic<'a, 'n>(&mut self, value: &'a Scalar<'n>) -> Result<QuadraticRef<'a, 'n, 'n>> {
        let radical = value.radical.as_ref().map(|(branch, b)| (*branch, b));
        check_quadratic_input(&value.center, radical, self.workspace, self.cancel)
    }

    pub(crate) fn scalars<'a>(&mut self, point: SupportPoint<'a>) -> Result<[Scalar<'a>; 2]> {
        Ok([self.scalar(point.0[0])?, self.scalar(point.0[1])?])
    }

    pub(crate) fn quadratics<'a, 'n>(&mut self, [x, y]: &'a [Scalar<'n>; 2]) -> Result<[QuadraticRef<'a, 'n, 'n>; 2]> {
        Ok([self.quadratic(x)?, self.quadratic(y)?])
    }

    pub(super) fn carrier<'a>(&mut self, carrier: SupportCarrier<'a>) -> Result<Carrier<'a>> {
        let (circle, parts) = match carrier {
            SupportCarrier::Line { a, b, c } => (false, [a, b, c]),
            SupportCarrier::Circle { h, k, radius_squared } => (true, [h, k, radius_squared]),
        };
        let [a, b, c] = parts;
        let values = [self.rational(a)?, self.rational(b)?, self.rational(c)?];
        let [a, b, c] = &values;
        if circle {
            require(matches!(c.numerator().sign(), IntegerSign::Positive))?;
        } else {
            require(!matches!((a.numerator().sign(), b.numerator().sign()), (IntegerSign::Zero, IntegerSign::Zero)))?;
        }
        Ok(Carrier { circle, values })
    }

    pub fn points(&mut self, left: SupportPoint<'_>, right: SupportPoint<'_>, circle: Option<RationalCircleInput<'_, '_, '_>>) -> Result<Ordering> {
        let l = self.scalars(left)?;
        let r = self.scalars(right)?;
        let [lx, ly] = self.quadratics(&l)?;
        let [rx, ry] = self.quadratics(&r)?;
        self.predicates.points(PointInput { x: &lx, y: &ly }, PointInput { x: &rx, y: &ry }, circle)
    }

    pub fn on_carrier(&mut self, point: SupportPoint<'_>, carrier: CanonicalCarrier<'_, '_, '_>) -> Result<()> {
        let point = self.scalars(point)?;
        let [x, y] = self.quadratics(&point)?;
        require(self.predicates.point_membership(PointInput { x: &x, y: &y }, carrier)?)
    }

    pub fn extreme(&mut self, point: SupportPoint<'_>, circle: RationalCircleInput<'_, '_, '_>) -> Result<Option<Ordering>> {
        let point = self.scalars(point)?;
        let [x, y] = self.quadratics(&point)?;
        self.predicates.horizontal_extreme(PointInput { x: &x, y: &y }, circle)
    }

    /// 指定参考起点之后的单圈顺序。直线保持字典序；同圆时把起点前段移至末尾。
    pub fn after(
        &mut self,
        origin: SupportPoint<'_>,
        left: SupportPoint<'_>,
        right: SupportPoint<'_>,
        circle: Option<RationalCircleInput<'_, '_, '_>>,
    ) -> Result<Ordering> {
        if circle.is_some() {
            let l = self.points(left, origin, circle)? == Ordering::Less;
            let r = self.points(right, origin, circle)? == Ordering::Less;
            if l != r {
                return Ok(l.cmp(&r));
            }
        }
        self.points(left, right, circle)
    }
}

pub(crate) struct Scalar<'a> {
    center: RationalRef<'a, 'a>,
    radical: Option<(QuadraticBranch, RationalRef<'a, 'a>)>,
}

pub(super) struct Carrier<'a> {
    circle: bool,
    values: [RationalRef<'a, 'a>; 3],
}

impl Carrier<'_> {
    pub fn circle(&self) -> Option<RationalCircleInput<'_, '_, '_>> {
        let [h, k, radius_squared] = &self.values;
        self.circle.then_some(RationalCircleInput { h, k, radius_squared })
    }

    pub fn view(&self) -> CanonicalCarrier<'_, '_, '_> {
        let [a, b, c] = &self.values;
        match self.circle() {
            Some(circle) => CanonicalCarrier::Circle(circle),
            None => CanonicalCarrier::Line(RationalLineInput { a, b, c }),
        }
    }
}
