//! 原序尾表每条轮廓两字，分别为首来源号与声明的开闭位。
use super::{PublishedWireVisitReport, Range};
use cosmos_intersection::ContourClosure;
use cosmos_support_checker::PublishedSource;

impl PublishedWireVisitReport {
    fn contour_words(&self) -> Option<&[u64]> {
        let words = self.words.as_ref()?.as_slice();
        words.get(words.len().checked_sub(self.contours.checked_mul(2)?)?..)
    }

    pub fn contour_count(&self) -> usize { self.contours }

    /// O(1) 取已核非空轮廓的来源范围和开闭声明。最后一条止于来源总数。
    pub fn contour(&self, i: usize) -> Option<(Range<usize>, ContourClosure)> {
        if i >= self.contours { return None; }
        let words = self.contour_words()?.get(i.checked_mul(2)?..)?;
        let first = usize::try_from(*words.first()?).ok()?;
        let end = match words.get(2) {
            Some(n) => usize::try_from(*n).ok()?,
            None => self.sources,
        };
        let closure = match words[1] {
            0 => ContourClosure::Open,
            1 => ContourClosure::Closed,
            _ => return None,
        };
        Some((first..end, closure))
    }

    /// @brief 从真实的展平来源号恢复所属轮廓、局部号和同轮廓前后继。
    /// @post 仅已声明闭合的首尾相连。端点坐标不参与，越界返回 None。
    /// @complexity C 条原轮廓，时间 O(log(C+1))，常数空间。
    /// @thread_safety 只读自持报告，不访问已释放的原线集。
    pub fn source(&self, id: usize) -> Option<PublishedSource> {
        if id >= self.sources { return None; }
        let words = self.contour_words()?;
        let (mut lo, mut hi) = (0, self.contours);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if words[2 * mid] <= id as u64 { lo = mid + 1; } else { hi = mid; }
        }
        let contour = lo.checked_sub(1)?;
        let (ids, closure) = self.contour(contour)?;
        let closed = matches!(closure, ContourClosure::Closed);
        let previous = if id > ids.start { Some(id - 1) } else { closed.then_some(ids.end - 1) };
        let next = if id + 1 < ids.end { Some(id + 1) } else { closed.then_some(ids.start) };
        Some(PublishedSource { contour, fragment: id - ids.start, closure, previous, next })
    }
}
