//! 二次域构造与有限根式求值的借用布局。

use crate::{RationalSlot, RationalWorkspace};
use cosmos_foundation::{Error, ErrorCode, Result};

/// N 个有理槽与八个自然数工作槽。只借外层已初始化存储，不持有预算或底层 owner。
pub struct FieldStorage<'a, const N: usize> {
    pub slots: [RationalSlot<'a>; N],
    pub arithmetic: RationalWorkspace<'a>,
}

impl<'a, const N: usize> FieldStorage<'a, N> {
    /// 按各有理槽的单幅值字数及八个通用槽的单槽字数计算总字数。
    /// 槽间可有不同宽度，零宽度允许留给实际运行中未到达的分支。
    pub fn words(widths: [usize; N], work: usize) -> Result<usize> {
        let limit = || Error::new(ErrorCode::RepresentationCapacityExceeded);
        let total = widths
            .into_iter()
            .try_fold(0usize, usize::checked_add)
            .ok_or_else(limit)?;
        total
            .checked_mul(2)
            .and_then(|n| work.checked_mul(8)?.checked_add(n))
            .ok_or_else(limit)
    }

    /// 完整预检后独占分区，只沿前缀借用，时间和控制空间 O(N)，无分配或元素初始化。
    /// 逐步算术仍须核实际容量，各槽成功写出的有效前缀才可读取。
    pub fn from_buffer(buffer: &'a mut [u32], widths: [usize; N], work: usize) -> Result<Self> {
        if buffer.len() < Self::words(widths, work)? {
            return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
        }
        let mut remaining = buffer;
        let mut take = |n| {
            let (first, tail) = core::mem::take(&mut remaining).split_at_mut(n);
            remaining = tail;
            first
        };
        let slots = widths.map(|n| RationalSlot {
            numerator: take(n),
            denominator: take(n),
        });
        let [r0, r1, r2, r3, r4, r5, r6, r7] = [(); 8].map(|()| take(work));
        Ok(Self {
            slots,
            arithmetic: RationalWorkspace {
                r0,
                r1,
                r2,
                r3,
                r4,
                r5,
                r6,
                r7,
            },
        })
    }
}

impl RationalSlot<'_> {
    /// 顺序重借，不保留写入资格或形成已完成数值。
    pub fn reborrow(&mut self) -> RationalSlot<'_> {
        RationalSlot {
            numerator: &mut *self.numerator,
            denominator: &mut *self.denominator,
        }
    }
}
