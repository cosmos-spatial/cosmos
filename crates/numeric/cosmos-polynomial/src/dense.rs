//! 借用规范系数的稠密一元值。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldTable, IntegerSign, RationalRef, field_integer};

/// 按次数增序的稠密多项式。零的有效长度为零，最高有效系数非零。
/// 槽宽和槽数固定，借用独占已初始化字区。允许调用方构造整数或有理系数。
pub struct Polynomial<'a> {
    table: FieldTable<'a>,
    len: usize,
    failed: bool,
}

impl<'a> Polynomial<'a> {
    /// 返回保留容量所需的字数，含槽内描述。调用方负责字区的预算和寿命。
    pub fn words(capacity: usize, width: usize) -> Result<usize> {
        FieldTable::words(capacity, width)
    }

    /// 使用独占字区形成零多项式，O(capacity)，逐槽检查取消。
    pub fn new(storage: &'a mut [u32], capacity: usize, width: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        Ok(Self { table: FieldTable::new(storage, capacity, width, cancel)?, len: 0, failed: false })
    }

    /// 成功写入一个规范系数，同时维护有效长度。失效写入后整值不可读，直至清零。
    /// 有效长度可能向低次回退，逐槽检查取消。越界或精度耗尽从错误区分。
    pub fn set(&mut self, index: usize, value: &RationalRef<'_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
        self.len(cancel)?;
        if index >= self.capacity() {
            return Err(short());
        }
        self.failed = true;
        self.table.set(index, value, cancel)?;
        if !zero(value) {
            self.len = self.len.max(index + 1);
        } else if index + 1 == self.len {
            while self.len > 0 && zero(&self.table.get(self.len - 1, cancel)?) {
                self.len -= 1;
            }
        }
        self.failed = false;
        Ok(())
    }

    /// 规范有效长度，O(1)。未完成值与零值分别返回错误和 0。
    pub fn len(&self, cancel: CancellationToken<'_>) -> Result<usize> {
        observe(cancel)?;
        if self.failed {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(self.len)
    }

    /// 受检零值判断。
    pub fn is_zero(&self, cancel: CancellationToken<'_>) -> Result<bool> {
        Ok(self.len(cancel)? == 0)
    }

    /// 借出系数，有效范围外为零。结果不得超过表的寿命，O(1)。
    pub fn coefficient(&self, index: usize, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        if index < self.len(cancel)? {
            self.table.get(index, cancel)
        } else {
            field_integer(IntegerSign::Zero, &[], cancel)
        }
    }

    /// 保留槽数，含尾部零槽。
    pub fn capacity(&self) -> usize {
        self.table.capacity()
    }

    /// 清除当前值。此前写入失败时逐槽清除，成功后槽可复用。
    pub fn clear(&mut self, cancel: CancellationToken<'_>) -> Result<()> {
        let count = if self.failed { self.capacity() } else { self.len };
        self.failed = true;
        observe(cancel)?;
        for i in 0..count {
            self.table.clear(i, cancel)?;
        }
        self.len = 0;
        self.failed = false;
        Ok(())
    }

    pub(crate) fn copy_from(&mut self, source: &Polynomial<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let n = source.len(cancel)?;
        if n > self.capacity() {
            return Err(short());
        }
        self.clear(cancel)?;
        for i in 0..n {
            self.set(i, &source.coefficient(i, cancel)?, cancel)?;
        }
        Ok(())
    }

    pub(crate) fn require_integer(&self, cancel: CancellationToken<'_>) -> Result<()> {
        for i in 0..self.len(cancel)? {
            if self.coefficient(i, cancel)?.denominator().limbs() != [1] {
                return Err(input());
            }
        }
        Ok(())
    }
}

pub(crate) fn zero(x: &RationalRef<'_, '_>) -> bool {
    matches!(x.numerator().sign(), IntegerSign::Zero)
}

pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        return Err(Error::new(ErrorCode::Cancelled));
    }
    Ok(())
}

pub(crate) fn short() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

pub(crate) fn input() -> Error {
    Error::new(ErrorCode::ContractMismatch)
}

pub(crate) fn one(cancel: CancellationToken<'_>) -> Result<RationalRef<'static, 'static>> {
    field_integer(IntegerSign::Positive, &[1], cancel)
}

pub(crate) fn positive_word<'a>(value: &'a [u32; 1], cancel: CancellationToken<'_>) -> Result<RationalRef<'a, 'static>> {
    if value[0] == 0 {
        field_integer(IntegerSign::Zero, &[], cancel)
    } else {
        field_integer(IntegerSign::Positive, value, cancel)
    }
}
