//! 图元分量及其生成森林。冻结表前部按输入原号索引，后部每条边占两个字。

use super::RoundSupportConnectivity;
use crate::segment_profile::ClearanceMapCost;
use cosmos_memory::SharedBuffer;

/// 几何上彼此可达的来源组。用 connectivity 读取闭集或并集内部的连通定义。
pub struct RoundSupportComponents {
    pub(super) words: SharedBuffer<u32>,
    pub(super) connectivity: RoundSupportConnectivity,
    pub(super) sources: usize,
    pub(super) materials: usize,
    pub(super) groups: usize,
    pub(super) cost: ClearanceMapCost,
}

impl RoundSupportComponents {
    /// 原切片长度，包含零直径出现。
    pub fn source_count(&self) -> usize { self.sources }
    /// 正直径出现数，重合图元分别计入。
    pub fn material_count(&self) -> usize { self.materials }
    /// 本结果使用的连通定义。
    pub fn connectivity(&self) -> RoundSupportConnectivity { self.connectivity }
    /// 当前定义下的连通分量数。空材料为零。
    pub fn component_count(&self) -> usize { self.groups }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }

    /// O(1) 取得所在组的最小原号。下标越界或该项直径为零时返回 None。
    pub fn representative(&self, index: usize) -> Option<u32> {
        let &id = self.words.as_slice()[..self.sources].get(index)?;
        (id != u32::MAX).then_some(id)
    }

    /// 枚举足以连接每组的真实接触对。并集内部模式下只使用曲段或面积接触。
    /// 原号从小到大排列，边的选择和先后顺序不保证。
    /// M 个非空原图元、C 个分量恰有 M−C 对。遍历用时 O(M−C)，无分配。
    pub fn witnesses(&self) -> impl ExactSizeIterator<Item = [u32; 2]> + '_ {
        self.words.as_slice()[self.sources..].chunks_exact(2).map(|pair| [pair[0], pair[1]])
    }
}
