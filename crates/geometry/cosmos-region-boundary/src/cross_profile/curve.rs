use crate::window_clip::ClipRational as Q;

/// 同一对称轴的一段投影曲线。载体值参与规范边键，来源号只解释真实输入的载体。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Curve {
    Line([Q; 3]),
    Circle([Q; 3]),
}

impl Curve {
    pub fn height(self, axis: Q, x: Q) -> Option<Q> {
        match self {
            Self::Line([_, b, c]) => Q::ZERO.sub(c)?.div(b)?.sub(axis)?.square(),
            Self::Circle([h, _, r2]) => r2.sub(x.sub(h)?.square()?),
        }
    }

    /// @brief 查找同轴曲线在投影开区间内的相等横坐标。
    /// @note 两圆的平方高度差为一次式。水平线与圆在限定投影内最多两根。
    /// 无理横坐标、重合或切触返回 None，交由通用精确路径。
    /// @complexity 固定宽受检算术，时间和控制空间 O(1)。
    pub fn roots(self, other: Self, axis: Q, [lo, hi]: [Q; 2]) -> Option<[Option<Q>; 2]> {
        match (self, other) {
            (Self::Circle([a, _, aa]), Self::Circle([b, _, bb])) => {
                if a == b {
                    return (aa != bb).then_some([None; 2]);
                }
                let two = Q::new(2, 1)?;
                // 在 a 的局部坐标计算，避免绝对制造坐标平方及无谓通分。
                let d = b.sub(a)?;
                let x = a.add(aa.sub(bb)?.add(d.square()?)?.div(d.mul(two)?)?)?;
                Some([(lo < x && x < hi).then_some(x), None])
            }
            (l @ Self::Line(_), Self::Circle([h, _, r2]))
            | (Self::Circle([h, _, r2]), l @ Self::Line(_)) => {
                let delta = r2.sub(l.height(axis, lo)?)?;
                if delta < Q::ZERO { return Some([None; 2]); }
                let squared = |x: Q| x.sub(h)?.square();
                let min = if lo <= h && h <= hi { Q::ZERO } else { squared(lo)?.min(squared(hi)?) };
                let max = squared(lo)?.max(squared(hi)?);
                if delta < min || delta > max { return Some([None; 2]); }
                if delta == Q::ZERO { return None; }
                let root = delta.square_root()?;
                let [left, right] = [h.sub(root)?, h.add(root)?];
                Some([(lo < left && left < hi).then_some(left), (lo < right && right < hi).then_some(right)])
            }
            (Self::Line(_), Self::Line(_)) => (self.height(axis, lo)? != other.height(axis, lo)?).then_some([None; 2]),
        }
    }
}

/// 一段已发布投影弧的上下两边。来源分别保存输入号和稳定边号。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ProfileSide {
    pub top: Curve,
    pub bottom: Curve,
    pub top_source: [usize; 2],
    pub bottom_source: [usize; 2],
}

impl ProfileSide {
    pub(super) fn upper_height(self, axis: Q, x: Q) -> Option<Q> { self.top.height(axis, x) }
}
