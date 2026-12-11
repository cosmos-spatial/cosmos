//! 在同一次精确运算的有限局部根基内保存规范有理系数。

mod arithmetic;
mod expression;
mod quotient;

pub use expression::RadicalExpression;

use crate::{FieldStorage, FieldTable, IntegerSign, RationalRef, field_integer, four_radical_sign};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 此工作区内的行号。成功数值须复制其系数，行号不能进入冻结结果或延伸到下一次运算。
pub struct RadicalWorkspace<'s, 'r, 'c> {
    table: FieldTable<'s>,
    next: usize,
    roots: &'r [&'r RationalRef<'r, 'r>],
    storage: FieldStorage<'s, 22>,
    cancel: CancellationToken<'c>,
}

impl<'s, 'r, 'c> RadicalWorkspace<'s, 'r, 'c> {
    /// @brief 为 rows 个局部表达式及其真实符号计算预检完整初始化字区。
    /// @param width 有理系数和中间有理分量的每个幅值的字数。
    /// @complexity k≤4，每行 2^k 个系数。总字数 O((rows·2^k+1)·width)。
    pub fn words(rows: usize, root_count: usize, width: usize) -> Result<usize> {
        let entries = rows.checked_mul(row_size(root_count)?).ok_or_else(capacity)?;
        FieldTable::words(entries, width)?
            .checked_add(FieldStorage::<22>::words([width; 22], width)?)
            .ok_or_else(capacity)
    }

    /// @pre 缓冲由单调用独占且已初始化，根内数为严格正的有理数。
    /// @post 只使用已检查的前缀。每行独立发布给本次运算的下一步。
    pub fn new(
        words: &'s mut [u32],
        rows: usize,
        roots: &'r [&'r RationalRef<'r, 'r>],
        width: usize,
        cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        observe(cancel)?;
        if roots.iter().any(|root| !matches!(root.numerator().sign(), IntegerSign::Positive)) {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let total = Self::words(rows, roots.len(), width)?;
        let entries = rows.checked_mul(row_size(roots.len())?).ok_or_else(capacity)?;
        let words = words.get_mut(..total).ok_or_else(capacity)?;
        let (table, work) = words.split_at_mut(FieldTable::words(entries, width)?);
        Ok(Self {
            table: FieldTable::new(table, entries, width, cancel)?,
            roots,
            next: 0,
            storage: FieldStorage::from_buffer(work, [width; 22], width)?,
            cancel,
        })
    }

    /// @brief 复制当前根基中的非零项，缺省项为零。每个掩码至多出现一次。
    pub fn row(&mut self, terms: &[(usize, &RationalRef<'_, '_>)]) -> Result<usize> {
        let row = self.reserve()?;
        for (mask, value) in terms {
            if *mask >= self.width() {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
            self.table.set(row + mask, value, self.cancel)?;
        }
        Ok(row)
    }

    /// @brief 复制小整数常数。
    pub fn integer(&mut self, value: i32) -> Result<usize> {
        let sign = match value.cmp(&0) {
            Ordering::Equal => IntegerSign::Zero,
            Ordering::Greater => IntegerSign::Positive,
            Ordering::Less => IntegerSign::Negative,
        };
        let words = [value.unsigned_abs()];
        let value = field_integer(sign, if value == 0 { &[] } else { &words }, self.cancel)?;
        self.row(&[(0, &value)])
    }

    /// @brief 借出该行指定项的规范有理值。
    pub fn coefficient(&self, row: usize, mask: usize) -> Result<RationalRef<'_, '_>> {
        self.require_row(row)?;
        if mask >= self.width() {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        self.table.get(row + mask, self.cancel)
    }

    /// @brief 按指定正根的实值取符号，保留相关根产生的精确零。
    pub fn sign(&mut self, row: usize) -> Result<Ordering> {
        self.require_row(row)?;
        let zero = field_integer(IntegerSign::Zero, &[], self.cancel)?;
        let mut values: [_; 16] = core::array::from_fn(|_| None);
        let width = self.width();
        for (mask, value) in values.iter_mut().take(width).enumerate() {
            *value = Some(self.table.get(row + mask, self.cancel)?);
        }
        let refs = values.each_ref().map(|value| value.as_ref().unwrap_or(&zero));
        four_radical_sign(self.roots, &refs[..width], &mut self.storage, self.cancel)
    }

    fn width(&self) -> usize { 1 << self.roots.len() }

    fn require_row(&self, row: usize) -> Result<()> {
        if row >= self.next || row % self.width() != 0 {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(())
    }

    fn reserve(&mut self) -> Result<usize> {
        observe(self.cancel)?;
        let row = self.next;
        let end = row.checked_add(self.width()).ok_or_else(capacity)?;
        if end > self.table.capacity() {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        self.next = end;
        Ok(row)
    }
}

fn row_size(root_count: usize) -> Result<usize> {
    if root_count > 4 {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    Ok(1 << root_count)
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> { crate::common::observe(cancel) }

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
