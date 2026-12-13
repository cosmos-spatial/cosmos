//! 按原号建立真实接触森林。端盘只能证实接触，不能排除闭支撑其他位置的接触。

use super::{RoundSupportConnectivity, boxes, dimension, distance, forest::Forest};
use crate::error::{observe_at, rejected};
use crate::segment_profile::{ClearanceSupport, RoundSupport, route::RoundScratch};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::RegionIntersectionDimension::{Area, Curve, Empty, Point as Isolated};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// 首尾盘都属于闭材料。整周没有几何接缝，只选取已知圆上点。
fn caps(item: RoundSupport) -> Result<[RoundSupport; 2]> {
    let point = |[x, y]: [i32; 2]| Point::try_from_i32(RawPoint32::new(x, y));
    let ends = match item.support {
        ClearanceSupport::Point(p) => [p; 2],
        ClearanceSupport::Circle { through, .. } => [through; 2],
        ClearanceSupport::Fragment(Segment { start, end } | Arc { start, end, .. }) => {
            [point(start)?, point(end)?]
        }
    };
    Ok(ends.map(|p| RoundSupport { support: ClearanceSupport::Point(p), diameter_nm: item.diameter_nm }))
}

/// @brief 以同一连通定义检查端盘和整件材料。临时几何工作区只为所选分支建立。
/// @pre 支撑和正直径出现数已校验。所有权、输入原号和取消状态属于本次调用。
/// @post 闭集含孤立点接触。并集内部要求沿曲段接触或有面积交，端盘只能用面积交。
/// @complexity N 个原号，B 个实际展开的有序盒对，O((N+B) log(N+1)) 时间，O(N) 暂存。
pub(super) fn find<'l>(
    input: &[RoundSupport], materials: usize, connectivity: RoundSupportConnectivity,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Forest<'l>> {
    match connectivity {
        RoundSupportConnectivity::Closed => {
            let mut work = RoundScratch::new(ledger, cancel);
            select(input, materials, ledger, cancel, |pair, _| {
                match distance::compare(pair, 0, &mut work, cancel)? {
                    Equal => Ok(true),
                    Greater => Ok(false),
                    Less => Err(rejected()),
                }
            })
        }
        RoundSupportConnectivity::UnionInterior => {
            let mut work = dimension::Work::new(ledger, cancel);
            select(input, materials, ledger, cancel, |pair, caps_only| {
                match work.classify(pair)? {
                    Area => Ok(true),
                    // 正半径圆盘若只有边界接触，至多一个点。
                    Curve if caps_only => Err(rejected()),
                    Curve => Ok(true),
                    Empty | Isolated => Ok(false),
                }
            })
        }
    }
}

/// 只用端盘建立充分证据。若最终两项异组，它们在扫描期间始终异组。
/// 任一满足本次判据的原号对必有闭盒交，故不能遗漏跨组的连接。
fn select<'l>(
    input: &[RoundSupport], materials: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    mut joins: impl FnMut([RoundSupport; 2], bool) -> Result<bool>,
) -> Result<Forest<'l>> {
    let mut forest = Forest::new(input, materials, ledger, cancel)?;
    if materials < 2 { return Ok(forest); }
    let mut tail = None;
    for (index, &value) in input.iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if value.diameter_nm == 0 { continue; }
        let j = u32::try_from(index).map_err(|_| crate::error::capacity_error())?;
        let [first, last] = caps(value)?;
        if let Some((i, prev)) = tail {
            // j 首次出现，尚未加入前缀中的任何分量。
            if joins([prev, first], true)? { forest.connect([i, j], cancel)?; }
        }
        tail = Some((j, last));
    }
    if forest.groups() > 1 {
        boxes::visit([input; 2], [materials; 2], 0, ledger, cancel, |ids @ [i, j]| {
            if i >= j || !forest.separate(ids)? { return Ok(()); }
            let a = *input.get(i as usize).ok_or_else(rejected)?;
            let b = *input.get(j as usize).ok_or_else(rejected)?;
            if joins([a, b], false)? { forest.connect(ids, cancel)?; }
            Ok(())
        })?;
    }
    Ok(forest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::ErrorCode;

    #[test]
    fn a_cap_chain_needs_no_quadratic_pair_scan_or_box_workspace() {
        let center = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
        let item = RoundSupport { support: ClearanceSupport::Point(center), diameter_nm: 3 };
        let mut items = [item; 64];
        let cancel = CancellationToken::empty();
        // 以下账目只覆盖 find 的动态暂存。64 个成员和 63 条边可容纳，双侧闭盒表不能。
        let ledger = ResourceLedger::new(0, 0, 4096, 4096).unwrap();
        {
            let proof = find(&items, items.len(), RoundSupportConnectivity::Closed, &ledger, cancel).unwrap();
            assert_eq!((proof.groups(), proof.edges().len()), (1, 63));
        }
        items[63].support = ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(8, 0)).unwrap());
        let e = find(&items, items.len(), RoundSupportConnectivity::Closed, &ledger, cancel).err().unwrap();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        ledger.seal().unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    }
}
