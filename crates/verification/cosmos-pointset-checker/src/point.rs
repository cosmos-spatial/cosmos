use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};

use crate::{RawPoint32, RawPoint64, diagnostics};

pub(crate) const COORDINATE_LIMIT: i64 = 1_000_000_000;

pub(crate) fn in_range((x, y): (i64, i64)) -> bool {
    (-COORDINATE_LIMIT..=COORDINATE_LIMIT).contains(&x)
        && (-COORDINATE_LIMIT..=COORDINATE_LIMIT).contains(&y)
}

/// 固定 P0 坐标系中的合法整纳米点，可独立保存。默认值为原点。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    /// 检查两轴闭区间后生成合法点。时间和空间 O(1)，无动态申请。
    pub fn try_from_i32(raw: RawPoint32) -> Result<Self> {
        Self::try_from_i64(RawPoint64::new(i64::from(raw.x()), i64::from(raw.y())))
    }

    /// 以 i64 核验两轴，再受检收窄。越界错误的原始批次索引缺省。
    pub fn try_from_i64(raw: RawPoint64) -> Result<Self> {
        let coords = (raw.x(), raw.y());
        if !in_range(coords) {
            let error = Error {
                code: ErrorCode::CoordinateOutOfRange,
                stage: Some(ErrorStage::InputValidation),
                input_index: None,
            };
            return Err(diagnostics::invalid_point(error, coords));
        }
        let (x, y) =
            narrow(coords).ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        Ok(Self { x, y })
    }

    pub const fn x(self) -> i32 {
        self.x
    }

    pub const fn y(self) -> i32 {
        self.y
    }

    /// 仅用于已验收存储的按值读回；证明由同一冻结载荷的最终检查提供。
    pub(crate) fn from_certified_word(word: u64) -> Self {
        let (x, y) = unpack(word);
        Self { x, y }
    }
}

pub(crate) fn narrow((x, y): (i64, i64)) -> Option<(i32, i32)> {
    Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))
}

/// 保留两个带符号 i32 的位模式。此载荷布局独立于构造工作区的平移排序键。
pub(crate) fn pack(x: i32, y: i32) -> u64 {
    (u64::from(x as u32) << 32) | u64::from(y as u32)
}

pub(crate) fn unpack(word: u64) -> (i32, i32) {
    ((word >> 32) as i32, word as i32)
}
