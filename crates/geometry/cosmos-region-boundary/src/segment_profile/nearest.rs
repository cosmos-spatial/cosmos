//! 非静止源段到单个支撑的正距候选。只提出参数与排名，由检查侧核销。

use super::Query;
use crate::ClearanceSupport;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_support_checker::DirectedFragment;

/// 源段两端、目标两端和圆心在同一参数分母下的不同位置。
pub struct Landmarks {
    pub n: [i128; 5],
    pub len: usize,
}

/// @brief 提出全部可能成为最小分量端点的有理参数，分母为源段长度平方。
/// @pre 源和目标为合法 P0 输入，源段非静止。只有零距已排除时才用这些位置求最小值。
/// @post 各端点或圆心投影截到 [0,1]，含域端，按原行程严格递增。
/// @complexity 至多五项定宽运算，按值返回，无共享状态。
pub fn landmarks(query: Query) -> Result<Landmarks> {
    let [a,b] = query.path.map(|p| [i128::from(p.x()),i128::from(p.y())]);
    let [dx,dy] = [b[0]-a[0],b[1]-a[1]];
    let q = dx*dx + dy*dy;
    if q == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let mut result = Landmarks { n: [0,q,0,0,0], len: 2 };
    let mut project = |[x,y]: [i32; 2]| {
        let along = (i128::from(x)-a[0])*dx + (i128::from(y)-a[1])*dy;
        // 端点已经在表中，域外投影自然归入对应端点。
        if along <= 0 || along >= q { return; }
        let i = result.n[..result.len].partition_point(|&n| n < along);
        if result.n[i] == along { return; }
        result.n.copy_within(i..result.len, i+1);
        result.n[i] = along;
        result.len += 1;
    };
    match query.target {
        ClearanceSupport::Point(p) | ClearanceSupport::Circle { center: p, .. } => project([p.x(),p.y()]),
        ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }) => {
            project(start);
            project(end);
        }
        ClearanceSupport::Fragment(DirectedFragment::Arc { start, end, center, .. }) => {
            project(start);
            project(end);
            project(center);
        }
    }
    Ok(result)
}

/// 直段最多五项，圆行程最多六项。保留当前前缀全部并列。比较回调借用本次调用的精确值和独占字区，失败不交付掩码。
pub fn minimum_mask(len: usize, mut compare: impl FnMut(usize,usize) -> Result<Ordering>) -> Result<u8> {
    if !(2..=6).contains(&len) { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let (mut best, mut mask) = (0, 1u8);
    for i in 1..len {
        match compare(i,best)? {
            Less => { best = i; mask = 1 << i; }
            Equal => mask |= 1 << i,
            Greater => {}
        }
    }
    Ok(mask)
}
