use super::height_key::HeightKey;
use crate::{
    ArrangementComponents, ExactCoordinate, FragmentIntersectionPoint, PrimitiveFragment,
    overlap_preflight::invalid, segment_workspace::comparison,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, QuadraticComparisonCapacity, QuadraticRef, RadicalRef,
    RationalRef, compare_bound_radical, compare_radical,
};
use core::cmp::Ordering;

pub(super) struct Geometry<'s, 'c> {
    pub(super) skeleton: &'s ArrangementComponents<'s, 's, 's, 's>,
    pub(super) workspace: &'s mut [u32],
    pub(super) capacity: &'c QuadraticComparisonCapacity,
    pub(super) cancel: CancellationToken<'c>,
}

impl Geometry<'_, '_> {
    pub(super) fn compare(
        &mut self,
        a: RadicalRef<'_, '_, '_>,
        b: RadicalRef<'_, '_, '_>,
    ) -> Result<Ordering> {
        compare_radical(
            a,
            b,
            comparison(self.workspace, self.capacity),
            self.capacity,
            self.cancel,
        )
    }

    /// 从同一骨架的顶点或圆载体读取两个精确纵坐标。
    /// 整数闭包络严格分离即可判序，接触、重叠或无法构造时使用完整根式比较。
    /// 复用当前独占比较工作区，保留精确相等与取消。
    pub(super) fn bound_y_order(&mut self, a: HeightKey, b: HeightKey) -> Result<Ordering> {
        compare_bound_radical(
            height(self.skeleton, a)?,
            height(self.skeleton, b)?,
            comparison(self.workspace, self.capacity),
            self.capacity,
            self.cancel,
        )
    }

    pub(super) fn y_against(
        &mut self,
        bound: HeightKey,
        y: &RationalRef<'_, '_>,
    ) -> Result<Ordering> {
        self.compare(height(self.skeleton, bound)?, rational(y))
    }

    pub(super) fn order_vertices(&mut self, a: usize, b: usize, axis: usize) -> Result<Ordering> {
        self.compare(
            coordinate(self.skeleton, a, axis)?.radical()?,
            coordinate(self.skeleton, b, axis)?.radical()?,
        )
    }
}

pub(super) fn rational<'a, 'n, 'd>(v: &'a RationalRef<'n, 'd>) -> RadicalRef<'a, 'n, 'd> {
    (&QuadraticRef::rational(v)).into()
}

pub(super) struct Scalar<'s> {
    pub(super) center: &'s RationalRef<'s, 's>,
    pub(super) root: Option<(QuadraticBranch, &'s RationalRef<'s, 's>)>,
}

impl<'s> Scalar<'s> {
    pub(super) fn radical(self) -> Result<RadicalRef<'s, 's, 's>> {
        match self.root {
            Some((branch, b)) => RadicalRef::new(self.center, branch, b),
            None => Ok(rational(self.center)),
        }
    }

    fn constructed(coord: &'s ExactCoordinate<'s>) -> Self {
        let (center, root) = coord.components();
        Self { center, root }
    }
}

pub(super) fn coordinate<'s>(
    skeleton: &'s ArrangementComponents<'_, '_, '_, '_>,
    vertex: usize,
    axis: usize,
) -> Result<Scalar<'s>> {
    match skeleton.point(vertex).ok_or_else(invalid)? {
        FragmentIntersectionPoint::Input(point) => {
            let value = [point.x, point.y][axis];
            let root = value
                .radicand()
                .map(|r| {
                    let branch = match value.sign() {
                        IntegerSign::Positive => QuadraticBranch::Positive,
                        IntegerSign::Negative => QuadraticBranch::Negative,
                        IntegerSign::Zero => return Err(invalid()),
                    };
                    Ok((branch, r))
                })
                .transpose()?;
            Ok(Scalar {
                center: value.center(),
                root,
            })
        }
        FragmentIntersectionPoint::Constructed(point) => {
            Ok(Scalar::constructed([point.x(), point.y()][axis]))
        }
    }
}

pub(super) fn carrier<'a, 'n, 'd>(
    skeleton: &ArrangementComponents<'_, 'a, 'n, 'd>,
    atom: usize,
) -> Result<PrimitiveFragment<'a, 'n, 'd>> {
    let events = skeleton.rotation().events();
    let source = events.edge(atom).ok_or_else(invalid)?.carrier_source();
    events.source_fragment(source).ok_or_else(invalid)
}

fn height<'s>(
    skeleton: &'s ArrangementComponents<'_, '_, '_, '_>,
    value: HeightKey,
) -> Result<RadicalRef<'s, 's, 's>> {
    match value {
        HeightKey::Vertex(vertex) => coordinate(skeleton, vertex, 1)?.radical(),
        HeightKey::Extremum(atom, branch) => {
            let PrimitiveFragment::Arc { circle, .. } = carrier(skeleton, atom)? else {
                return Err(invalid());
            };
            RadicalRef::new(circle.k, branch, circle.radius_squared)
        }
    }
}
