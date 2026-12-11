use crate::error::{capacity_error, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Frozen, SharedBuffer};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{DiskContactKind, RegionIntersectionDimension, disk_contacts};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

use super::order::Orders;

/// 同一 P0 平面内的整纳米圆心和整纳米直径。正直径对应解析闭圆盘。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Disk {
    pub center: Point,
    pub diameter_nm: u32,
}

/// 一对不同源圆盘，按从零开始的原输入位置由小到大记录。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiskContact {
    pub indices: [u64; 2],
    pub kind: DiskContactKind,
}

impl DiskContact {
    /// 两份闭圆盘的普通交维度。
    pub const fn dimension(self) -> RegionIntersectionDimension { self.kind.dimension() }
}

/// 已完成调用的资源事实。高水位包括借用输入、固定控制以及动态暂存与结果。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiskContactCost {
    pub closed_box_pairs: u64,
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
}

/// 独立自持、只读的闭圆盘查询结果。载荷每对恰用两个 `u64`，另有共享控制块。
pub struct DiskContacts {
    pub(super) words: SharedBuffer<u64>,
    pub(super) cost: DiskContactCost,
}

impl DiskContacts {
    pub fn len(&self) -> usize { self.words.len() / 2 }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    pub fn cost(&self) -> DiskContactCost { self.cost }

    /// 按结果位置读取一个命中，越界返回 `None`。时间 O(1)，无分配。
    pub fn get(&self, index: usize) -> Option<DiskContact> {
        let offset = index.checked_mul(2)?;
        decode(self.words.as_slice().get(offset..)?)
    }

    /// 每个命中读取一次，时间 O(K)，无分配。结果行之间的顺序不构成合同。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = DiskContact> + '_ {
        self.words.as_slice().chunks_exact(2).map(|row| decode(row).expect("已核对冻结圆盘关系"))
    }
}

pub(super) fn decode(words: &[u64]) -> Option<DiskContact> {
    let [packed, kind, ..] = *words else { return None };
    Some(DiskContact {
        indices: [packed >> 32, packed & u64::from(u32::MAX)],
        kind: DiskContactKind::decode(kind)?,
    })
}

/// @brief 按实际命中数申请精确长度。候选写进将交付的同一载荷，冻结不复制。
/// @pre `hits` 已独立推导，排序和闭端秩已核对。调用方随后核对该冻结载荷。
/// @complexity N 个非空来源、B 个闭盒对，O((N+B) log(N+1)) 时间，O(K) 结果空间。
pub(super) fn build<'l>(input: &[Disk], orders: &mut Orders<'_>, hits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let layout = BufferLayout::for_capacity(hits.checked_mul(2).ok_or_else(capacity_error)?)?;
    let mut building = BudgetedBuffer::try_allocate(ledger, layout)?;
    if hits != 0 {
        let mut loan = building.loan();
        orders.visit(cancel, |_, pair| {
            let original = pair.map(|id| input[id]);
            if let Some(kind) = disk_contacts::classify(original.map(|d| (d.center.x(), d.center.y(), d.diameter_nm))) {
                require(loan.len() < loan.capacity())?;
                let source = |id| u32::try_from(id).map_err(|_| capacity_error());
                let (a, b) = (source(pair[0])?, source(pair[1])?);
                loan.append((u64::from(a) << 32) | u64::from(b))?;
                loan.append(kind as u64)?;
            }
            Ok(())
        })?;
    }
    if building.len() != layout.capacity() { return Err(rejected()); }
    building.freeze(layout.capacity()).map_err(|(error, _)| error)
}
