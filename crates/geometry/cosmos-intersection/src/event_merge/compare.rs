use crate::{
    FragmentIntersectionPoint, PointInput, RationalCircleInput,
    fragment_interval::view,
    segment_order::{circular, lexical},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::QuadraticComparisonCapacity;
use core::cmp::Ordering;

pub(crate) struct Comparison<'w, 'c> {
    pub(crate) workspace: &'w mut [u32],
    pub(crate) capacity: &'c QuadraticComparisonCapacity,
    pub(crate) cancel: CancellationToken<'c>,
}

impl Comparison<'_, '_> {
    /// 将点借给同批精确谓词。分类暂存可在回调内立即复用。
    pub(crate) fn with_point<T>(
        &mut self,
        point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        operation: impl FnOnce(PointInput<'_, '_, '_>, &mut Self) -> Result<T>,
    ) -> Result<T> {
        match point {
            FragmentIntersectionPoint::Input(point) => operation(*point, self),
            FragmentIntersectionPoint::Constructed(point) => {
                let x = view(point.x(), self.workspace, self.capacity, self.cancel)?;
                let y = view(point.y(), self.workspace, self.capacity, self.cancel)?;
                operation(PointInput { x: &x, y: &y }, self)
            }
        }
    }

    /// 构造点的二次视图只借幅值，分类区可立即给另一坐标或最终比较复用。
    pub(crate) fn points(
        &mut self,
        left: FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        right: FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        circle: Option<RationalCircleInput<'_, '_, '_>>,
    ) -> Result<Ordering> {
        use FragmentIntersectionPoint::{Constructed, Input};
        let (lx, ly, rx, ry);
        let left = match left {
            Input(point) => point,
            Constructed(point) => {
                lx = view(point.x(), self.workspace, self.capacity, self.cancel)?;
                ly = view(point.y(), self.workspace, self.capacity, self.cancel)?;
                PointInput { x: &lx, y: &ly }
            }
        };
        let right = match right {
            Input(point) => point,
            Constructed(point) => {
                rx = view(point.x(), self.workspace, self.capacity, self.cancel)?;
                ry = view(point.y(), self.workspace, self.capacity, self.cancel)?;
                PointInput { x: &rx, y: &ry }
            }
        };
        match circle {
            Some(circle) => circular(
                left,
                right,
                circle.h,
                circle.k,
                self.workspace,
                self.capacity,
                self.cancel,
            ),
            None => lexical(left, right, self.workspace, self.capacity, self.cancel),
        }
    }
}
