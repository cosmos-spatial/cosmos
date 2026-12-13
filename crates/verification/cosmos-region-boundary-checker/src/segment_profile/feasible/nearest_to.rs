//! 一种容器只提供一个点目标查询入口。由原路径类型决定所需的结果容量与数学路径。

use super::{FeasibleParameters, FeasibleWindow, domain::Domain, super::map::Path};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;

/// 各类原路径只保存自持输入。'static 限定路径类型，返回值仍借用调用方的可行域。
pub trait PointObjective: Path + 'static {
    type Minimum<'a>;

    fn minimum<'a>(
        domain: Domain<'a,Self>, h: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self::Minimum<'a>>>;
}

impl<S: PointObjective> FeasibleParameters<'_,S> {
    /// 在完整可行域上最小化到固定点的距离。空域返回 None。
    pub fn nearest_to(&self, reference: Point) -> Result<Option<S::Minimum<'_>>> {
        self.nearest_to_with_cancel(reference,CancellationToken::empty())
    }

    /// @brief 求下确界和全部达值时刻。静止源和圆心常值保留整个非空域。
    /// @pre 参考点与行程处在同一坐标系。同步查询借用原集。
    /// @post None 只表示空域。用 attained 判存在，圆行程另用 pair_attained 判所选时刻。
    /// @complexity R 个分量用 O(log(R+1)) 次精确比较，固定暂存，失败或取消无部分结果。
    pub fn nearest_to_with_cancel(
        &self, reference: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<S::Minimum<'_>>> {
        S::minimum(Domain::Full(self),reference,cancel)
    }
}

impl<S: PointObjective> FeasibleWindow<'_,S> {
    /// 只在当前窗口内求最近时刻。仍用原行程的参数。
    pub fn nearest_to(&self, reference: Point) -> Result<Option<S::Minimum<'_>>> {
        self.nearest_to_with_cancel(reference,CancellationToken::empty())
    }

    /// @brief 给出已验窗口内的全部最优分量。窗口不环绕，不把开界补为闭界。
    /// @pre 同坐标系参考点。同步查询借用原图、原可行集与本窗口。
    /// @post 空窗口为 None。下确界可以未达到，圆心常值另查 pair_attained。失败无部分结果。
    /// @complexity R 个窗口内分量用 O(log(R+1)) 次比较，独占常数额外空间。
    pub fn nearest_to_with_cancel(
        &self, reference: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<S::Minimum<'_>>> {
        S::minimum(Domain::Window(self),reference,cancel)
    }
}
