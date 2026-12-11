//! 复用已完成的点集合或重叠组件，无第二份幅值与几何状态。
use crate::{
    CandidatePoints, FragmentIntersectionComponent, FragmentIntersectionPoint,
    FragmentIntersectionStorage, OverlapComponent, OverlapComponents,
};

/// 零至两个最大连通分量。容器借用原始数值及独立输出；工作区可立即复用。
/// 成功结果由执行入口形成，仅用于库内普通闭支撑交。
pub struct FragmentIntersection<'o, 'a, 'n, 'd> {
    storage: FragmentIntersectionStorage<'o, 'a, 'n, 'd>,
}

impl<'o, 'a, 'n, 'd> FragmentIntersection<'o, 'a, 'n, 'd> {
    pub(crate) fn points(points: CandidatePoints<'o>) -> Self {
        Self {
            storage: FragmentIntersectionStorage::Points(points),
        }
    }

    pub(crate) fn overlap(overlap: OverlapComponents<'a, 'n, 'd>) -> Self {
        Self {
            storage: FragmentIntersectionStorage::Overlap(overlap),
        }
    }

    /// 按值返回实际存储分支。匹配后，另一分支的寿命不再约束取得的容器，O(1)。
    pub fn into_storage(self) -> FragmentIntersectionStorage<'o, 'a, 'n, 'd> {
        self.storage
    }

    /// 分量数，O(1)。
    pub fn len(&self) -> usize {
        match &self.storage {
            FragmentIntersectionStorage::Points(points) => points.len(),
            FragmentIntersectionStorage::Overlap(overlap) => overlap.len(),
        }
    }

    /// 是否没有公共点，O(1)。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// O(1) 读取分量。越界返回 None，索引仅表示枚举位置。
    pub fn get(&self, index: usize) -> Option<FragmentIntersectionComponent<'_, 'o, 'a, 'n, 'd>> {
        use FragmentIntersectionComponent::{Arc, Point, Segment};
        use FragmentIntersectionPoint::{Constructed, Input};
        match &self.storage {
            FragmentIntersectionStorage::Points(points) => {
                Some(Point(Constructed(points.get(index)?)))
            }
            FragmentIntersectionStorage::Overlap(overlap) => Some(match overlap.get(index)? {
                OverlapComponent::Point(p) => Point(Input(*p)),
                OverlapComponent::Segment(s) => Segment(s),
                OverlapComponent::Arc(a) => Arc(a),
            }),
        }
    }
}
