use super::RadicalWorkspace;
use cosmos_foundation::{Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 当前工作区中 C+B√D 的头三行。外层根取非负实根，D 可以是底域的表达式。
#[derive(Clone, Copy)]
pub struct RadicalExpression {
    pub constant: usize,
    pub weight: usize,
    pub radicand: usize,
}

impl RadicalWorkspace<'_, '_, '_> {
    /// @brief 精确求一层外根表达式的符号。允许根落回底域且允许结果为零。
    /// @pre 根内数真实非负；负值为合同错误。每个行号属于本工作区的当前结果。
    /// @complexity 最多增加四行，四次底域符号和三次底域乘法。
    pub fn sign_expression(&mut self, value: RadicalExpression) -> Result<Ordering> {
        let radicand = self.sign(value.radicand)?;
        if radicand == Ordering::Less {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let first = self.sign(value.constant)?;
        let last = self.sign(value.weight)?;
        if radicand == Ordering::Equal || last == Ordering::Equal || first == last {
            return Ok(first);
        }
        if first == Ordering::Equal {
            return Ok(last);
        }
        let cc = self.mul(value.constant, value.constant)?;
        let bb = self.mul(value.weight, value.weight)?;
        let bbd = self.mul(bb, value.radicand)?;
        let difference = self.sub(cc, bbd)?;
        Ok(orient(self.sign(difference)?, first))
    }

    /// @brief 判定 (C+B√D)+E√F 的真实符号，D、F 均为底域非负量。
    /// @post 严格异号时比较平方差，产生的表达式只剩一个外根。
    /// 根相关或结果恰为零保持真实判定，无形式共轭除法。
    pub fn sign_two_roots(
        &mut self,
        first: RadicalExpression,
        last_weight: usize,
        last_radicand: usize,
    ) -> Result<Ordering> {
        let radicand = self.sign(last_radicand)?;
        if radicand == Ordering::Less {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let left = self.sign_expression(first)?;
        let right = self.sign(last_weight)?;
        if radicand == Ordering::Equal || right == Ordering::Equal || left == right {
            return Ok(left);
        }
        if left == Ordering::Equal {
            return Ok(right);
        }
        let cc = self.mul(first.constant, first.constant)?;
        let bb = self.mul(first.weight, first.weight)?;
        let bbd = self.mul(bb, first.radicand)?;
        let ee = self.mul(last_weight, last_weight)?;
        let eef = self.mul(ee, last_radicand)?;
        let sum = self.add(cc, bbd)?;
        let constant = self.sub(sum, eef)?;
        let cb = self.mul(first.constant, first.weight)?;
        let weight = self.add(cb, cb)?;
        let difference = self.sign_expression(RadicalExpression { constant, weight, ..first })?;
        Ok(orient(difference, left))
    }
}

fn orient(result: Ordering, sign: Ordering) -> Ordering {
    if sign == Ordering::Less { result.reverse() } else { result }
}
