//! 共享二次域的精确点及载体求交结果。
use crate::ExactCoordinate;
use crate::candidate_kind::CandidateKind;

/// 精确构造同时配对的两个坐标，属于同一二次域或均为有理值。
/// 双无理坐标的根内数乘积为有理平方，因而属于同一实二次域。
/// 载体入口不筛端点；片段入口完成闭区间筛选，均不签发公共点身份或 Checker 结论。
pub struct ExactPoint<'o> {
    pub(crate) x: ExactCoordinate<'o>,
    pub(crate) y: ExactCoordinate<'o>,
}

impl<'o> ExactPoint<'o> {
    /// 借出 x 坐标；O(1)，只读且不延长输出幅值的寿命。
    pub fn x(&self) -> &ExactCoordinate<'o> {
        &self.x
    }
    /// 借出 y 坐标；O(1)，无工作区或共享可写状态。
    pub fn y(&self) -> &ExactCoordinate<'o> {
        &self.y
    }
}

/// 成功完整交付零、一或两个不同交点；只有输出存储是寿命依赖。
/// 相切重根只占第一位；系数重标度可能交换枚举位置，不保证几何排序。
pub struct CandidatePoints<'o> {
    pub(crate) points: CandidateKind<'o>,
}

impl<'o> CandidatePoints<'o> {
    /// 已完成候选数，O(1)，不因失败或未知状态返回部分结果。
    pub fn len(&self) -> usize {
        match self.points {
            CandidateKind::Empty => 0,
            CandidateKind::One(_) => 1,
            CandidateKind::Two(_, _) => 2,
        }
    }
    /// 成功空集，O(1)，与容量不足或取消可区分。
    pub fn is_empty(&self) -> bool {
        matches!(self.points, CandidateKind::Empty)
    }
    /// 按枚举位置读取完整点，越界返回 None；O(1)，无分配或写入。
    pub fn get(&self, index: usize) -> Option<&ExactPoint<'o>> {
        match (&self.points, index) {
            (CandidateKind::One(p), 0) | (CandidateKind::Two(p, _), 0) => Some(p),
            (CandidateKind::Two(_, p), 1) => Some(p),
            _ => None,
        }
    }
}
