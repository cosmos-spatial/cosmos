//! 精确行程坐标所在的事件或开区间。视图借用同一次查询的冻结图。

use super::{path::Path, result::{ClearanceCounts, ClearanceMap}};
use core::cmp::Ordering;
use cosmos_memory::SharedBuffer;
use cosmos_pointset_checker::Point;

/// 所查坐标与所属单元。未落在事件上时，组号指向左侧事件。
/// 按值复制只复制坐标、索引和借用。各访问器为 O(1)，读取不申请存储。
#[derive(Clone, Copy)]
pub struct ClearanceLocation<'m, S: Path = [Point; 2]> {
    pub(super) map: &'m ClearanceMap<S>,
    pub(super) parameter: S::Parameter,
    pub(super) index: usize,
    pub(super) event: bool,
}

impl<S: Path> ClearanceLocation<'_, S> {
    /// 实际查询坐标。即使不同公式命中同一事件，也保留所查坐标的表达式。
    pub fn parameter(self) -> S::Parameter { self.parameter }
    pub fn group_index(self) -> usize { self.index }
    pub fn is_event(self) -> bool { self.event }

    /// 只读原组对应的点或右侧开区间计数。无需展开全部来源。
    pub fn counts(self) -> ClearanceCounts {
        let group = self.map.get(self.index).expect("位置组已核验");
        if self.event { group.at() } else { group.after().expect("位置处于两组之间") }
    }
}

/// 一个已定位单元内每个目标各自与阈值的关系。只读借用原图，不借用几何输入。
pub struct ClearanceStates<'m, S: Path = [Point; 2]> {
    pub(super) location: ClearanceLocation<'m, S>,
    pub(super) values: SharedBuffer<u8>,
}

pub(super) fn decode(value: u8) -> Option<Ordering> {
    match value {
        0 => Some(Ordering::Less),
        1 => Some(Ordering::Equal),
        2 => Some(Ordering::Greater),
        _ => None,
    }
}

impl<'m, S: Path> ClearanceStates<'m, S> {
    pub fn location(&self) -> ClearanceLocation<'m, S> { self.location }
    pub fn len(&self) -> usize { self.values.len() }
    pub fn is_empty(&self) -> bool { self.values.is_empty() }

    /// 按输入切片的原位置 O(1) 读取。编号越界时返回 None。
    pub fn get(&self, index: usize) -> Option<Ordering> {
        decode(*self.values.as_slice().get(index)?)
    }

    /// 按原序号列出全部目标，包括重复支撑和本组未变化的来源。遍历 O(N)，不分配。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, Ordering)> + '_ {
        self.values.as_slice().iter().enumerate().map(|(i, &value)| {
            (i as u32, decode(value).expect("来源分类已核验"))
        })
    }
}
