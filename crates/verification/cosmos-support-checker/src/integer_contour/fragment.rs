use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::ArcDirection;

/// 同一笛卡尔坐标系中的有向片段，坐标为整纳米。每轴范围为 ±1 m。
///
/// 起终点须相异。圆弧两端须与圆心等距，方向确定从起点到终点的唯一弧段，
/// 包括超过半圆的弧。整圆用两段或更多同向圆弧表示。超域返回
/// `CoordinateOutOfRange`，重合端点、不等半径及轮廓接续错误返回 `ContractMismatch`。
#[derive(Clone, Copy)]
pub enum DirectedFragment {
    /// 从起点到终点的直线段。
    Segment { start: [i32; 2], end: [i32; 2] },
    /// 沿指定方向从起点扫到终点的解析圆弧。
    Arc { start: [i32; 2], end: [i32; 2], center: [i32; 2], direction: ArcDirection },
}

impl DirectedFragment {
    pub(super) fn endpoints(self) -> [[i32; 2]; 2] {
        match self {
            Self::Segment { start, end } | Self::Arc { start, end, .. } => [start, end],
        }
    }

    /// 端点、圆心通过范围检查后，坐标差的绝对值至多 2×10⁹；
    /// 平方和至多 8×10¹⁸，直线常数绝对值至多 4×10¹⁸，均可用 i64 精确表示。
    pub(super) fn exact_coefficients(self) -> Result<[i64; 7]> {
        let [start, end] = self.endpoints();
        for point in [start, end] {
            validate_point(point)?;
        }
        if let Self::Arc { center, .. } = self {
            validate_point(center)?;
        }
        if start == end {
            return Err(input_error(ErrorCode::ContractMismatch));
        }
        let [x, y] = start.map(i64::from);
        let [u, v] = end.map(i64::from);
        let [a, b, c] = match self {
            Self::Segment { .. } => {
                let (a, b) = (y - v, u - x);
                [a, b, -(a * x + b * y)]
            }
            Self::Arc { center, .. } => {
                let [h, k] = center.map(i64::from);
                let square = |x: i64| x * x;
                let r = square(x - h) + square(y - k);
                if r == 0 || r != square(u - h) + square(v - k) {
                    return Err(input_error(ErrorCode::ContractMismatch));
                }
                [h, k, r]
            }
        };
        Ok([a, b, c, x, y, u, v])
    }
}

/// 校验单片段的整纳米输入，沿用轮廓入口的精确约束，不假设存在前后邻接。
pub fn validate_directed_fragment(fragment: DirectedFragment) -> Result<()> {
    fragment.exact_coefficients().map(|_| ())
}

fn validate_point(point: [i32; 2]) -> Result<()> {
    if point.iter().any(|p| p.unsigned_abs() > 1_000_000_000) {
        return Err(input_error(ErrorCode::CoordinateOutOfRange));
    }
    Ok(())
}

pub(super) fn input_error(code: ErrorCode) -> Error {
    Error { code, stage: Some(ErrorStage::InputValidation), input_index: None }
}
