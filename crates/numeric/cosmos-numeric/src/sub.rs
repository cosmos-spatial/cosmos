//! 完整比较写前拒绝负差，再在调用方初始化输出上执行精确减法。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{NaturalRef, NaturalCapacity, compare_natural, common::observe,
    sub_capacity::check_sub_output, sub_step::sub_step, sub_finish::finish_sub};

/// 精确返回 left−right；负差在首次写入前返回空上下文 IIV。
/// 输入规范且可只读别名；output已初始化、独占且不与活输入重叠。
/// 入口取消→位许可/完整初始化长度→完整比较→每至多256字的借位段→
/// 末借位及规范工厂；已确认错误不被迟到取消覆盖。位许可为 bit(left)，
/// 包含相等/零，不能因差小而跳过。末工厂独立观察取消，成功不尾轮询。
/// β位权不变量和机器算术界见 sub_step；零为空，尾部旧值无数学意义，
/// 不改变初始化长度。Err 无结果，编排退出 owner，不规范/消费半成品。
/// n=left字数，时间O(n)、额外O(1)，无申请或隐式扩容；仅借输出返回，
/// 输入/capacity/token只活到调用结束，无共享可写状态或公开续跑接口。
pub fn sub_natural<'out>(left: &NaturalRef<'_>, right: &NaturalRef<'_>, output: &'out mut [u32], capacity: &NaturalCapacity, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let preflight_view = &*output;
    let checked = check_sub_output(left, preflight_view, capacity);
    let max_bits = match checked { Ok(max_bits) => max_bits, Err(error) => return Err(error) };
    let compared = compare_natural(left, right, cancel);
    let order = match compared { Ok(order) => order, Err(error) => return Err(error) };
    match order {
        Ordering::Less => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
        Ordering::Equal | Ordering::Greater => (),
    }
    let left_limbs = left.limbs();
    let right_limbs = right.limbs();
    let mut next = 0_usize;
    let mut borrow = 0_u64;
    let mut used = 0_usize;
    loop {
        let step_output = &mut *output;
        let next_ref = &mut next;
        let borrow_ref = &mut borrow;
        let used_ref = &mut used;
        let stepped = sub_step(left_limbs, right_limbs, step_output, next_ref, borrow_ref, used_ref, cancel);
        let finished = match stepped { Ok(finished) => finished, Err(error) => return Err(error) };
        if finished { break; }
    }
    let finish_output = output;
    let completed = finish_sub(finish_output, next, borrow, used, max_bits, cancel);
    let natural = match completed { Ok(natural) => natural, Err(error) => return Err(error) };
    Ok(natural)
}
