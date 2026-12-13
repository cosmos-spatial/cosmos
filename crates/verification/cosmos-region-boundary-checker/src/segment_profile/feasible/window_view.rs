//! 原已验分量上的只读窗口。只保留首尾两项的精确交，中间项仍从原表读取。

use super::{FeasibleInterval, FeasibleParameters, super::map::Path};
use core::ops::{Bound, Range};

struct Span<P> {
    indices: Range<usize>,
    first: FeasibleInterval<P>,
    last: FeasibleInterval<P>,
}

/// 同一行程的限定可行集。视图借用已验可行集，取出的分量按值保存。
pub struct FeasibleWindow<'a, S: Path = [cosmos_pointset_checker::Point; 2]> {
    pub(super) original: &'a FeasibleParameters<'a, S>,
    span: Option<Span<S::Parameter>>,
}

impl<'a, S: Path> FeasibleWindow<'a, S> {
    pub(super) fn empty(original: &'a FeasibleParameters<'a, S>) -> Self {
        Self { original, span: None }
    }

    // 非空下标范围与两端相交分量已直接核验。
    pub(super) fn from_verified(
        original: &'a FeasibleParameters<'a, S>, indices: Range<usize>,
        first: FeasibleInterval<S::Parameter>, last: FeasibleInterval<S::Parameter>,
    ) -> Self {
        Self { original, span: Some(Span { indices, first, last }) }
    }

    /// 限定范围内极大可行分量数，孤立点也占一个分量。
    pub fn len(&self) -> usize { self.span.as_ref().map_or(0, |s| s.indices.len()) }
    pub fn is_empty(&self) -> bool { self.span.is_none() }

    /// O(1) 取第 i 个分量。端点仍是原路径坐标。
    pub fn get(&self, i: usize) -> Option<FeasibleInterval<S::Parameter>> {
        let span = self.span.as_ref()?;
        if i >= span.indices.len() { return None; }
        if i == 0 { return Some(span.first); }
        if i == span.indices.len()-1 { return Some(span.last); }
        self.original.get(span.indices.start.checked_add(i)?)
    }

    /// 按行程顺序读取所有分量，不再比较参数或申请字区。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = FeasibleInterval<S::Parameter>> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("窗口的分量范围已核验"))
    }

    /// 行程下确界及其可达性。空集返回 None，开界 Excluded 不能当作最小可行参数。
    pub fn infimum(&self) -> Option<Bound<S::Parameter>> {
        Some(self.span.as_ref()?.first.lower_bound())
    }

    /// 行程上确界及其可达性。空集返回 None，闭界 Included 给出最大可行参数。
    pub fn supremum(&self) -> Option<Bound<S::Parameter>> {
        Some(self.span.as_ref()?.last.upper_bound())
    }
}
