//! 规范自然数比较的外层编排；未完成步骤绝不作为 Equal。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use crate::{NaturalRef, compare_step::compare_step};

/// 精确比较两规范自然数；输入可共享只读别名，不写入或申请。
/// 每步入口先观察取消，每步至多比较 256 对；末完成步不增加尾观察。
/// 取消返回 Cancelled，内部读取失配返回 IIV，不把失败/未完成当 Equal。
/// 最坏时间 O(n)，n 为等长输入的字数；额外空间 O(1)，256 非毫秒保证。
/// 两视图及取消状态须活到调用结束，返回 Ordering 不持有任何借用。
pub fn compare_natural(left: &NaturalRef<'_>, right: &NaturalRef<'_>, cancel: CancellationToken<'_>) -> Result<Ordering> {
    let left_limbs = left.limbs();
    let right_limbs = right.limbs();
    let mut next = left_limbs.len();
    loop {
        let cursor = &mut next;
        let stepped = compare_step(left_limbs, right_limbs, cursor, cancel);
        let progress = match stepped { Ok(progress) => progress, Err(error) => return Err(error) };
        match progress { Some(order) => return Ok(order), None => () }
    }
}
