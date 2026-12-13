//! 只生成单个行程点或最近足点的候选格号。精确坐标的半格比较由调用者提供。

use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// @brief 在无限整格中选择最近格号，正负半格均归偶号。
/// @pre 真坐标绝对值小于 4×10⁹ nm。compare(h) 比较真坐标与 h/2，独占当前数值区。
/// @post 不在 i64 两端截断。候选尚须验证单元归属及输出表示范围。
/// @complexity 每轴至多 33 次精确比较，常数辅助空间，取消或数值失败原样退出。
pub fn nearest(
    origin: i64, pitch: u32, mut compare: impl FnMut(i128) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<i128> {
    if pitch == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let (o, p) = (i128::from(origin), i128::from(pitch));
    let margin = 4_000_000_000i128;
    let mut low = (-margin - o).div_euclid(p);
    let mut high = -(o - margin).div_euclid(p);
    // 两端按真实物理范围向外取整。即使用极端原点，|格号| 也小于 2^64。
    while low < high {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let k = low + (high - low) / 2;
        let order = compare(2 * o + (2*k + 1) * p)?;
        if order == Less || order == Equal && k % 2 == 0 {
            high = k;
        } else {
            low = k + 1;
        }
    }
    Ok(low)
}
