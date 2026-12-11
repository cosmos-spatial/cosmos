//! 按几何维度读取同一份查询结果，并保留点的存储来源。
use crate::{
    CandidatePoints, ExactPoint, OverlapArc, OverlapComponents, OverlapSegment, PointInput,
};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::{QuadraticRef, RadicalRef};
mod point_view;
pub use point_view::RefinedPointView;
pub(crate) use point_view::RefinedPointValues;

/// 消费完整交集后取得实际借用分支。只需保留当前分支使用的幅值存储。
pub enum FragmentIntersectionStorage<'o, 'a, 'n, 'd> {
    /// 异载体构造点，容器只借独立输出。
    Points(CandidatePoints<'o>),
    /// 同载体交分量，容器只借原输入数值。
    Overlap(OverlapComponents<'a, 'n, 'd>),
}

/// 完整交集的一个最大连通分量视图，枚举位置不参与几何身份。
pub enum FragmentIntersectionComponent<'r, 'o, 'a, 'n, 'd> {
    Point(FragmentIntersectionPoint<'r, 'o, 'a, 'n, 'd>),
    Segment(&'r OverlapSegment<'a, 'n, 'd>),
    Arc(&'r OverlapArc<'a, 'n, 'd>),
}

/// 孤立点的只读视图。两种来源使用相同的精确二次点语义。
pub enum FragmentIntersectionPoint<'r, 'o, 'a, 'n, 'd> {
    /// 同载体交集的原输入端点，可以直接继续用作 `PointInput`。
    Input(PointInput<'a, 'n, 'd>),
    /// 异载体交集的构造点，坐标幅值来自独立输出缓冲。
    Constructed(&'r ExactPoint<'o>),
}

impl<'r, 'o, 'a, 'n, 'd> FragmentIntersectionPoint<'r, 'o, 'a, 'n, 'd> {
    /// 借出 x 或 y 的真实根式用于精确比较。分量保持原有有理数资格，无复制或平方根分类。
    /// O(1)，只借原点或构造点的现有描述和幅值。轴仅允许 0、1。
    pub fn radical<'s>(&self, axis: usize) -> Result<RadicalRef<'s, 's, 's>>
    where 'r: 's, 'o: 's, 'a: 's, 'n: 's, 'd: 's {
        if axis > 1 { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        match self {
            Self::Input(point) => Ok([point.x, point.y][axis].into()),
            Self::Constructed(point) => {
                let (center, root) = [point.x(), point.y()][axis].components();
                match root {
                    Some((branch, value)) => RadicalRef::new(center, branch, value),
                    None => Ok((&QuadraticRef::rational(center)).into()),
                }
            }
        }
    }
}
