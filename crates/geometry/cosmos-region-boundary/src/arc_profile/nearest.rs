//! 正距时必要的辅助射线。覆盖按原来源核对，域端和接缝由验证侧单独保留。

use super::{CircularSource, Query};
use crate::ClearanceSupport;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

type V = [i64; 2];

fn delta(a: [i32; 2], b: [i32; 2]) -> V {
    [0,1].map(|i| i64::from(a[i])-i64::from(b[i]))
}

/// @brief 提出目标固定点、端点和内部驻点方向，不作角域过滤。
/// @pre query 已校验支撑及行程。前两槽按原点或起终点，后两槽为正反法向或圆心连线。
/// @post 缺席或与源心重合的槽为零向量，交给检查端按原始几何核销。
/// @complexity 固定四个槽，整纳米输入的坐标差适合 i64，无分配、无共享状态。
pub fn directions(query: Query) -> Result<[V; 4]> {
    let c = match query.source() {
        CircularSource::Arc(Arc { center, .. }) => center,
        CircularSource::Traversal(t) => [t.center.x(),t.center.y()],
        _ => return Err(Error::new(ErrorCode::ContractMismatch)),
    };
    let mut rays = [[0;2];4];
    rays[2] = match query.target() {
        ClearanceSupport::Point(p) => {
            rays[0] = delta([p.x(),p.y()],c);
            [0,0]
        }
        ClearanceSupport::Circle { center, .. } => delta([center.x(),center.y()],c),
        ClearanceSupport::Fragment(f) => {
            let (Segment { start,end } | Arc { start,end,.. }) = f;
            rays[0] = delta(start,c);
            rays[1] = delta(end,c);
            match f {
                Segment { .. } => {
                    let [x,y] = delta(end,start);
                    [-y,x]
                }
                Arc { center,.. } => delta(center,c),
            }
        }
    };
    rays[3] = rays[2].map(|x| -x);
    Ok(rays)
}
