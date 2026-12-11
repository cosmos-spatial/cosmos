use super::{RoundSegmentClearanceKind, order::{Orders, bounds}, query::Query};
use crate::error::{capacity_error, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Frozen, SharedBuffer};
use cosmos_region_boundary::round_segment_clearance::{RoundSegment, compare_round_segment_clearance};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::cmp::Ordering;

/// 从零开始的左右原序号与精确净距类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundSegmentClearance {
    pub indices: [u64; 2],
    pub kind: RoundSegmentClearanceKind,
}

/// 完成调用的计量。借用输入按两切片地址范围的并集计费，高水位含固定控制、暂存及结果。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundSegmentClearanceCost {
    pub closed_box_pairs: u64,
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
}

/// 自持只读的批量净距结果，行间顺序不构成合同。
pub struct RoundSegmentClearances {
    pub(super) words: SharedBuffer<u64>,
    pub(super) cost: RoundSegmentClearanceCost,
}

impl RoundSegmentClearances {
    pub fn len(&self) -> usize { self.words.len() / 2 }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    pub fn cost(&self) -> RoundSegmentClearanceCost { self.cost }

    /// 读取一个结果，越界返回 None，无分配。
    pub fn get(&self, index: usize) -> Option<RoundSegmentClearance> {
        decode(self.words.as_slice().get(index.checked_mul(2)?..)?)
    }

    /// 逐行值读取，时间 O(K)，无分配。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RoundSegmentClearance> + '_ {
        self.words.as_slice().chunks_exact(2).map(|row| decode(row).expect("冻结净距已核对"))
    }
}

pub(super) fn decode(words: &[u64]) -> Option<RoundSegmentClearance> {
    let [packed, kind, ..] = *words else { return None };
    let kind = match kind {
        0 => RoundSegmentClearanceKind::Less,
        1 => RoundSegmentClearanceKind::Equal,
        _ => return None,
    };
    Some(RoundSegmentClearance {
        indices: [packed >> 32, packed & u64::from(u32::MAX)],
        kind,
    })
}

/// @brief 以独立真命中数定容，将生产谓词识别的实际来源写入最终载荷。
/// @post 冻结后不复制，随后核对发布所消费的同一份存储。
/// @complexity N 个输入、B 个盒对、K 个真命中。时间 O((N+B) log(N+1))，结果 O(K)。
pub(super) fn build<'l>(query: Query<'_>, orders: Option<&mut Orders<'_>>, hits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let layout = BufferLayout::for_capacity(hits.checked_mul(2).ok_or_else(capacity_error)?)?;
    let mut building = BudgetedBuffer::try_allocate(ledger, layout)?;
    // 小批全程复核构造侧命中。独检报零时，零容量会拒绝构造侧发现的任何一行。
    if hits != 0 || query.direct() {
        let mut loan = building.loan();
        let mut produce = |[i, j]: [usize; 2], [left, right]: [RoundSegment; 2]| {
            let kind = match compare_round_segment_clearance(
                left.center, left.diameter_nm, right.center, right.diameter_nm, query.threshold,
            ) {
                Some(Ordering::Less) => RoundSegmentClearanceKind::Less,
                Some(Ordering::Equal) => RoundSegmentClearanceKind::Equal,
                _ => return Ok(()),
            };
            require(loan.len() < loan.capacity())?;
            let source = |id| u32::try_from(id).map(u64::from).map_err(|_| capacity_error());
            let pack = (source(i)? << 32) | source(j)?;
            loan.append(pack)?;
            loan.append(kind as u64)?;
            Ok(())
        };
        if let Some(orders) = orders {
            orders.visit(cancel, |_, ids| produce(ids, query.pair(ids)?))?;
        } else {
            // 小批逐对先排除严格分离的闭盒，剩余对使用同一解析谓词。
            query.visit_direct(cancel, |ids, pair| {
                let [a, b] = pair.map(|segment| bounds(segment, query.threshold));
                if a[0] <= b[1] && b[0] <= a[1] && a[2] <= b[3] && b[2] <= a[3] {
                    produce(ids, pair)?;
                }
                Ok(())
            })?;
        }
    }
    require(building.len() == layout.capacity())?;
    building.freeze(layout.capacity()).map_err(|(error, _)| error)
}
