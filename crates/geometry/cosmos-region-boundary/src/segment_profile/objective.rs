//! 可行直段上的点距离目标。这里只产生原行程投影和分量下标，不能签发最优参数。

use super::Parameter;
use core::cmp::Ordering::{self, Less};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_pointset::Point;

/// n/q 为在整段上截断的垂足参数，cut 为首个下端不小于该参数的分量下标。
#[derive(Clone, Copy)]
pub struct Projection {
    pub n: i128,
    pub q: i128,
    pub cut: usize,
}

/// @brief 沿行程参数定位可能最优的两个分量。静止路径由上层按常值处理。
/// @pre P0 非静止直段。比较回调按下端严格递增的原分量表读取，遵守本次取消令牌。
/// @post 分隔处可以是表末，也可以是投影正好等于开端的分量。比较失败原样退出。
/// @complexity R 个分量至多 O(log(R+1)) 次精确比较，不复制表或持有回调。
pub fn bracket(
    path: [Point;2], reference: Point, len: usize,
    mut compare_lower: impl FnMut(usize,Parameter) -> Result<Ordering>,
) -> Result<Projection> {
    let [a,b] = path.map(|p| [i128::from(p.x()),i128::from(p.y())]);
    let [dx,dy] = [b[0]-a[0],b[1]-a[1]];
    let q = dx*dx + dy*dy;
    if q == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let m = (i128::from(reference.x())-a[0])*dx + (i128::from(reference.y())-a[1])*dy;
    let n = m.clamp(0,q);
    let p = Parameter::ratio(n,q);
    let (mut low,mut high) = (0,len);
    while low < high {
        let mid = low + (high-low)/2;
        if compare_lower(mid,p)? == Less { low = mid+1; } else { high = mid; }
    }
    Ok(Projection { n, q, cut:low })
}
