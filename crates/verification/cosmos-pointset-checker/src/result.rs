use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::SharedBuffer;

use crate::{Point, PointSetIndex, diagnostics};

/// 自持、不可变的 P0 规范点集。非空值共享经检冻结载荷；默认空集无动态存储。
/// 两个集合同含完全相同的点时相等。相等比较最坏耗时 O(n)，其中 n 为较小点数，
/// 辅助空间 O(1)，无动态分配。
#[derive(Default)]
pub struct PointSet {
    words: Option<SharedBuffer<u64>>,
}

impl PartialEq for PointSet {
    fn eq(&self, other: &Self) -> bool {
        // 同一 P0 域内的严格字典序枚举唯一，每个载荷字与一个坐标对一一对应。
        self.words() == other.words()
    }
}

impl Eq for PointSet {}

impl PointSet {
    pub(crate) fn from_checked_words(words: SharedBuffer<u64>) -> Self {
        Self { words: Some(words) }
    }

    /// 返回规范去重后的点数。准入和最终检查保证其处于 u64 范围内。
    pub fn len(&self) -> u64 {
        self.words().len() as u64
    }

    pub fn is_empty(&self) -> bool {
        self.words().is_empty()
    }

    /// 无申请地共享同一不可变载荷。每次原子计数尝试 O(1)，竞争次数无固定上界。
    /// 共享计数达到容量时保留原值并返回错误。
    pub fn try_clone(&self) -> Result<Self> {
        let words = self
            .words
            .as_ref()
            .map(SharedBuffer::try_clone)
            .transpose()?;
        Ok(Self { words })
    }

    /// 受检读取规范序号处的点。越界阶段和原始输入索引缺省。
    /// 读取按值返回，时间 O(1)，结果可在本集合释放后继续使用。
    pub fn get<I: PointSetIndex + Copy>(&self, index: I) -> Result<Point> {
        let count = self.len();
        let Some(position) = index.in_bounds(count) else {
            return Err(diagnostics::invalid_index(index.position(), count));
        };
        let word = usize::try_from(position)
            .ok()
            .and_then(|slot| self.words().get(slot))
            .copied()
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        Ok(Point::from_certified_word(word))
    }

    /// 从当前集合借出可复制的正向迭代器，按规范顺序逐点取值。
    /// 建立和每步均为 O(1)，遍历期间不申请或修改结果。
    ///
    /// ```compile_fail,E0597
    /// use cosmos_pointset_checker::PointSet;
    /// let points = {
    ///     let set = PointSet::default();
    ///     set.iter()
    /// };
    /// let _ = points.count();
    /// ```
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Point> + Clone + '_ {
        self.words().iter().copied().map(Point::from_certified_word)
    }

    pub(crate) fn words(&self) -> &[u64] {
        self.words.as_ref().map_or(&[], SharedBuffer::as_slice)
    }

    /// 从原持有者取得完整请求量，包含坐标载荷与共享控制块。
    pub(crate) fn storage_bytes(&self) -> u64 {
        self.words.as_ref().map_or(0, SharedBuffer::allocation_bytes)
    }

    /// 调用方借用整份发布点集时应计入的实际元素、共享控制及结果对象字节。
    pub fn borrowed_bytes(&self)->Result<u64> {
        self.storage_bytes().checked_add(core::mem::size_of::<Self>() as u64)
            .ok_or_else(||Error::new(ErrorCode::RepresentationCapacityExceeded))
    }

    /// 已发布点集的实际载荷及共享控制区间。空集没有这两项申请。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.as_ref().map_or(Ok([[0; 2]; 2]), SharedBuffer::borrowed_allocation_ranges)
    }

    /// 比较仍存活的非空完整载荷视图。不同 PointSet 包装可持有同一份载荷。
    pub(crate) fn shares_storage_with(&self, other: &Self) -> bool {
        !self.is_empty() && core::ptr::eq(self.words(), other.words())
    }
}
