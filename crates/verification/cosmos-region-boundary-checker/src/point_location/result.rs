use cosmos_memory::SharedBuffer;

/// 整纳米查询点与有界精确闭区域的位置关系。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RegionPointLocation {
    /// 位于区域开内部。
    Interior = 0,
    /// 位于区域边界。
    Boundary = 1,
    /// 位于闭区域外。
    Exterior = 2,
}

impl RegionPointLocation {
    /// 两组边来自同一发布边界的原闭游走分划，穿越奇偶异或，真边界优先。
    pub(super) fn combine_disjoint_walks(self, other: Self) -> Self {
        match (self, other) {
            (Self::Boundary, _) | (_, Self::Boundary) => Self::Boundary,
            (left, right) if left != right => Self::Interior,
            _ => Self::Exterior,
        }
    }

    pub(super) fn decode(value: u8) -> Self {
        match value {
            0 => Self::Interior,
            1 => Self::Boundary,
            2 => Self::Exterior,
            _ => unreachable!("冻结定位结果只写入三态"),
        }
    }
}

/// 成功批量定位的受控工作集。峰值包含输入借用、固定控制、工作索引与结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionPointLocationCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
}

/// 对应原始输入次序的独立自持三态结果。重复位置保留各自的序号。
pub struct RegionPointLocations {
    pub(super) words: SharedBuffer<u8>,
    pub(super) cost: RegionPointLocationCost,
}

impl RegionPointLocations {
    pub fn len(&self) -> usize { self.words.len() }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    pub fn cost(&self) -> RegionPointLocationCost { self.cost }

    /// 按原查询序号读取，越界返回 `None`。O(1)，无分配。
    pub fn get(&self, index: usize) -> Option<RegionPointLocation> {
        self.words.as_slice().get(index).copied().map(RegionPointLocation::decode)
    }

    /// 按原查询次序读取，时间 O(M)，无分配。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RegionPointLocation> + '_ {
        self.words.as_slice().iter().copied().map(RegionPointLocation::decode)
    }
}
