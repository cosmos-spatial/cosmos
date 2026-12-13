//! 整条行程对一批原目标的严格排除。只依据原支撑上可实现的点对和已验证的包含盒。

use super::ClearanceSupport;
use crate::clearance_bounds::Source;
use crate::error::{capacity_error, observe_at, rejected};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::arc_profile::CircularSource;
use cosmos_support_checker::DirectedFragment::{Arc,Segment};

type P = [i32; 2];
fn xy(p: Point) -> P { [p.x(),p.y()] }

/// 盒与可行见证来自同一次查询的原始行程。不能使用延长线或弧所属圆的任意点。
pub(super) trait Path: Copy {
    fn originals(self) -> Result<(Source,[P; 2])>;
}

impl Path for [Point; 2] {
    fn originals(self) -> Result<(Source,[P; 2])> { Ok((Source::line(self)?,self.map(xy))) }
}

impl Path for CircularSource {
    fn originals(self) -> Result<(Source,[P; 2])> {
        let ends = match self {
            Self::Arc(Arc { start,end,.. }) => [start,end],
            Self::Traversal(t) => [xy(t.start);2],
            _ => return Err(rejected()),
        };
        Ok((Source::circular(self)?,ends))
    }
}

// 每项都在真实目标上，整圆用通过点。即使圆心在源行程上也不能用它代替圆周。
fn ends(target: ClearanceSupport) -> [P; 2] {
    match target {
        ClearanceSupport::Point(p) => [xy(p);2],
        ClearanceSupport::Circle { through,.. } => [xy(through);2],
        ClearanceSupport::Fragment(Segment { start,end } | Arc { start,end,.. }) => [start,end],
    }
}

fn distance(a: P,b: P) -> i128 {
    let axis = |i: usize| (i128::from(a[i])-i128::from(b[i])).pow(2);
    axis(0)+axis(1)
}

pub(super) struct Screen<'a> {
    bounds: Source,
    targets: &'a [ClearanceSupport],
    upper: u64,
}

impl<'a> Screen<'a> {
    /// @brief 校验完整输入并直接构造全局最短距离的一个可实现平方上界。
    /// @pre 源已校验，目标非空，原切片在本调用内稳定。每轴差≤2×10⁹，距离平方≤8×10¹⁸。
    /// @post 即使已找到零上界也完成所有目标的合同核对。错误保留原号。
    /// @complexity N 个目标，至多 4N 次整点平方距离计算，无动态分配、无跨调用状态。
    pub(super) fn new(
        path: impl Path, targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let (bounds,[a,b]) = path.originals()?;
        let mut best = None;
        for (i,&target) in targets.iter().enumerate() {
            observe_at(cancel,ErrorStage::InputValidation)?;
            target.validate().map_err(|error| Error { input_index: Some(i as u64), ..error })?;
            if best == Some(0) { continue; }
            let [p,q] = ends(target);
            let mut square = distance(a,p);
            if p != q { square = square.min(distance(a,q)); }
            if a != b {
                square = square.min(distance(b,p));
                if p != q { square = square.min(distance(b,q)); }
            }
            best = Some(best.map_or(square,|v: i128| v.min(square)));
        }
        let upper = u64::try_from(best.ok_or_else(rejected)?).map_err(|_| capacity_error())?;
        Ok(Self { bounds,targets,upper })
    }

    pub(super) fn len(&self) -> usize { self.targets.len() }

    /// 小于或等于上界的原号一律保留。无证明时不能排除，错误的证明必须拒绝。
    pub(super) fn excludes(&self, index: usize) -> Result<bool> {
        let target = *self.targets.get(index).ok_or_else(rejected)?;
        let Some(b) = self.bounds.far_candidate(target,self.upper) else { return Ok(false); };
        self.bounds.verify_far(target,self.upper,b)?;
        Ok(true)
    }
}
