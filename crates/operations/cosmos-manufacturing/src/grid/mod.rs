//! 在显式格号范围内做精确一次变换与相邻格分类。

mod capacity;
mod scalar;

pub use capacity::{GridLocationCapacity, grid_location_capacity};

use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, QuadraticBranch, QuadraticRef, RadicalRef, RationalRef, RationalSlot};

use crate::GridPosition;
use capacity::overflow;
use scalar::{compare_index, relative};

/// 一维等距制造格，点值为 `origin + index * spacing`，索引只在给定闭区间编码。
/// 格距与原点只借输入。查询域是同一单位下的精确有理或二次实坐标。
pub struct ManufacturingGrid<'a, 'n, 'd> {
    origin: &'a RationalRef<'n, 'd>,
    spacing: &'a RationalRef<'n, 'd>,
    limits: [i64; 2],
}

impl<'a, 'n, 'd> ManufacturingGrid<'a, 'n, 'd> {
    /// 核对正格距与非空闭编号范围。O(1) 时间和空间，无动态分配。
    pub fn new(origin: &'a RationalRef<'n, 'd>, spacing: &'a RationalRef<'n, 'd>, limits: [i64; 2]) -> Result<Self> {
        if !matches!(spacing.numerator().sign(), IntegerSign::Positive) || limits[0] > limits[1] {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        Ok(Self { origin, spacing, limits })
    }
}

/// 返回查询坐标在已编码闭范围的位置，或两相邻格号和相对半格的精确次序。
/// 先取消和容量预检，再一次构造无量纲坐标 `(point−origin)/spacing`。
/// 重复比较只构造窄整数格号，一次半格检查使用精确二分之一；从不执行舍入。
/// L 是输入最大分量位数，N 是可编码格号数。时间 O((log(N+1)+1)(L+64)³)，
/// 独占暂存 O(L+64) 位。无动态分配或几何所有者，成功值不借工作区或输入。
pub fn locate_grid_coordinate(
    point: &QuadraticRef<'_, '_, '_>, grid: &ManufacturingGrid<'_, '_, '_>, workspace: &mut [u32],
    capacity: &GridLocationCapacity, cancel: CancellationToken<'_>,
) -> Result<GridPosition> {
    observe(cancel)?;
    let bits = |v: &RationalRef<'_, '_>| v.numerator().magnitude().bit_len().max(v.denominator().bit_len());
    if workspace.len() < capacity.workspace_layout().capacity()
        || [point.center(), grid.origin, grid.spacing].into_iter().any(|v| bits(v) > capacity.input_bits)
        || point.radicand().is_some_and(|v| bits(v) > capacity.input_bits)
    {
        return Err(overflow());
    }
    let w = capacity.relative_words;
    let (values, workspace) = workspace.split_at_mut(4 * w);
    let mut pieces = values.chunks_exact_mut(w);
    let slots = core::array::from_fn(|_| RationalSlot {
        numerator: pieces.next().expect("相对值分区已预检"),
        denominator: pieces.next().expect("相对值分区已预检"),
    });
    let (center, root) = relative(point, grid, slots, workspace, capacity, cancel)?;
    let rational = QuadraticRef::rational(&center);
    let value = match &root {
        None => (&rational).into(),
        Some(b) => {
            let branch = if matches!(point.sign(), IntegerSign::Negative) { QuadraticBranch::Negative } else { QuadraticBranch::Positive };
            RadicalRef::new(&center, branch, b)?
        }
    };
    let position = locate(value, grid.limits, workspace, capacity, cancel)?;
    observe(cancel)?;
    Ok(position)
}

fn locate(value: RadicalRef<'_, '_, '_>, [mut lo, mut hi]: [i64; 2], workspace: &mut [u32],
    capacity: &GridLocationCapacity, cancel: CancellationToken<'_>) -> Result<GridPosition> {
    match compare_index(value, lo, false, workspace, capacity, cancel)? {
        Ordering::Less => return Ok(GridPosition::BelowRange),
        Ordering::Equal => return Ok(GridPosition::Exact(lo)),
        Ordering::Greater => (),
    }
    match compare_index(value, hi, false, workspace, capacity, cancel)? {
        Ordering::Greater => return Ok(GridPosition::AboveRange),
        Ordering::Equal => return Ok(GridPosition::Exact(hi)),
        Ordering::Less => (),
    }
    // 宽域的差至多 2^64−1。循环严格保持 lo<value<hi 并缩小整数区间。
    while i128::from(hi) - i128::from(lo) > 1 {
        let mid = i64::try_from(i128::from(lo) + (i128::from(hi) - i128::from(lo)) / 2).map_err(|_| overflow())?;
        match compare_index(value, mid, false, workspace, capacity, cancel)? {
            Ordering::Less => hi = mid,
            Ordering::Equal => return Ok(GridPosition::Exact(mid)),
            Ordering::Greater => lo = mid,
        }
    }
    let half = compare_index(value, lo, true, workspace, capacity, cancel)?;
    Ok(GridPosition::Between { lower: lo, upper: hi, half })
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
