use cosmos_foundation::{Error, ErrorCode, Result};

/// 相对弦起点、以格距为单位的整数圆心族 `base + t*step`，其中 `t` 为任意整数。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LatticeCircleCenters {
    pub base: [i128; 2],
    pub step: [i128; 2],
}

/// 给定在同一各向同性格上的非零整数弦位移，返回全部精确等半径整数圆心。
/// 两轴异奇偶时无解，返回 `None`。同端位移以 `ContractMismatch` 拒绝。
/// 两轴采用完整 `i64` 位移域，先转入 `i128` 再相加、取负或减半。
/// Euclid 最多 O(log(max(|dx|, |dy|)+1)) 轮，辅助空间 O(1)，无分配。
pub fn relative_lattice_circle_centers(displacement: [i64; 2]) -> Result<Option<LatticeCircleCenters>> {
    centers(displacement.map(i128::from))
}

/// 给定同一各向同性格的两个完整 `i64` 格号端点，返回相对 `start` 的整数圆心族。
/// 两轴均先拓宽到 `i128` 再作差，接受至多 65 个带符号位的位移。
/// 如需绝对圆心，在 `i128` 中把相对基点加到起点；族内结果可能超出 `i64` 编码范围。
/// 异奇偶无解返回 `None`，同端返回 `ContractMismatch`，复杂度及分配合同同位移入口。
pub fn relative_lattice_circle_centers_from_endpoints(start: [i64; 2], end: [i64; 2]) -> Result<Option<LatticeCircleCenters>> {
    let [sx, sy] = start.map(i128::from);
    let [ex, ey] = end.map(i128::from);
    centers([ex - sx, ey - sy])
}

fn centers([x, y]: [i128; 2]) -> Result<Option<LatticeCircleCenters>> {
    if x == 0 && y == 0 {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let x_odd = x & 1 != 0;
    if x_odd != (y & 1 != 0) { return Ok(None); }
    // 两个 i64 端点之差的绝对值至多 u64::MAX。Euclid 可保持原来的无符号位宽。
    let [a, b] = [x, y].map(|d| u64::try_from(d.unsigned_abs()).map_err(|_| Error::new(ErrorCode::InternalInvariantViolation)));
    let (mut a, mut b) = (a?, b?);
    while b != 0 { (a, b) = (b, a % b); }
    let g = i128::from(a);
    // 只用等距方程的奇偶及正交性，避免物化全宽弦的平方。基点分子小于 2^65。
    // 除 gcd 后的垂直本原向量生成全部齐次解。
    let step = [-y / g, x / g];
    let base = if x_odd { [(x + step[0]) / 2, (y + step[1]) / 2] } else { [x / 2, y / 2] };
    Ok(Some(LatticeCircleCenters { base, step }))
}
