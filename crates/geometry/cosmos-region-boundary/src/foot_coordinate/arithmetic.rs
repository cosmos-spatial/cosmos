//! 距离公式只在这里区分定宽整数和同一局部行表的有序对。静态派发，不分配。

use super::value::{Value, Work};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 仅供本模块的正分母平方距离使用。任一操作失败均不提供数值或符号。
pub(super) trait Arithmetic {
    type N: Copy;
    fn zero(&mut self) -> Result<Self::N>;
    fn add(&mut self, x: Self::N, y: Self::N) -> Result<Self::N>;
    fn sub(&mut self, x: Self::N, y: Self::N) -> Result<Self::N>;
    fn mul(&mut self, x: Self::N, y: Self::N) -> Result<Self::N>;
    fn square(&mut self, x: Self::N) -> Result<Self::N>;
    fn scale(&mut self, x: Self::N, k: i128) -> Result<Self::N>;
    fn sign(&mut self, x: Self::N) -> Result<Ordering>;
}

pub(super) struct Checked;

fn overflow() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }

// 无工作区、输入校验、取消或外部调用。容量错误只可能来自这三个受检整数运算。
impl Arithmetic for Checked {
    type N = i128;
    fn zero(&mut self) -> Result<i128> { Ok(0) }
    fn add(&mut self, x: i128, y: i128) -> Result<i128> { x.checked_add(y).ok_or_else(overflow) }
    fn sub(&mut self, x: i128, y: i128) -> Result<i128> { x.checked_sub(y).ok_or_else(overflow) }
    fn mul(&mut self, x: i128, y: i128) -> Result<i128> { x.checked_mul(y).ok_or_else(overflow) }
    fn square(&mut self, x: i128) -> Result<i128> { self.mul(x,x) }
    fn scale(&mut self, x: i128, k: i128) -> Result<i128> { self.mul(x,k) }
    fn sign(&mut self, x: i128) -> Result<Ordering> { Ok(x.cmp(&0)) }
}

pub(super) struct Radical<'a, 's, 'r, 'c> {
    pub w: &'a mut Work<'s, 'r, 'c>,
    pub delta: usize,
    pub cancel: CancellationToken<'a>,
}

impl Arithmetic for Radical<'_, '_, '_, '_> {
    type N = Value;
    fn zero(&mut self) -> Result<Value> {
        let zero = self.w.integer(0)?;
        Ok(Value { a: zero, b: zero })
    }
    fn add(&mut self, x: Value, y: Value) -> Result<Value> { x.add(self.w,y) }
    fn sub(&mut self, x: Value, y: Value) -> Result<Value> { x.sub(self.w,y) }
    fn mul(&mut self, x: Value, y: Value) -> Result<Value> { x.mul(self.w,y,self.delta) }
    fn square(&mut self, x: Value) -> Result<Value> { x.square(self.w,self.delta) }
    fn scale(&mut self, x: Value, k: i128) -> Result<Value> { x.scale(self.w,k,self.cancel) }
    fn sign(&mut self, x: Value) -> Result<Ordering> { x.sign(self.w,self.delta) }
}
