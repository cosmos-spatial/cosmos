//! 借用初始化输出的精确自然数加法；不取得 owner 或隐式扩容。

use cosmos_foundation::{CancellationToken, Result};
use crate::{NaturalRef, NaturalCapacity, common::observe, add_capacity::check_add_output,
    add_step::add_step, add_finish::finish_add};

/// 精确返回 left+right，只借用调用方已初始化的私有候选输出。
/// 两输入规范且可只读别名；输出必须与活输入不重叠、可丢弃并独占。
/// 入口取消先于写前容量检查；位许可和初始化长度不足均为表示容量错误，
/// 此时输出保持。每段至多256字前观察取消，规范完成再独立观察。
/// 逐字 carry/used 不变量及 u64 上界见 add_step；补末进位而不截断。
/// Err 无数值视图，编排须退出 owner，不重解释/消费半成品或原地续跑。
/// 成功为唯一规范前缀，零为空，尾部旧值无数学意义；不改变初始化长度。
/// n=max 输入有效字数，时间 O(n)、辅助 O(1)，外层初始化成本另计；无申请。
/// 返回寿命仅依 output，输入/capacity/token只须活到调用结束，无共享可写状态。
pub fn add_natural<'out>(left: &NaturalRef<'_>, right: &NaturalRef<'_>, output: &'out mut [u32], capacity: &NaturalCapacity, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let preflight_view = &*output;
    let checked = check_add_output(left, right, preflight_view, capacity);
    let max_bits = match checked { Ok(max_bits) => max_bits, Err(error) => return Err(error) };
    let left_limbs = left.limbs();
    let right_limbs = right.limbs();
    let mut next = 0_usize;
    let mut carry = 0_u64;
    let mut used = 0_usize;
    loop {
        let step_output = &mut *output;
        let next_ref = &mut next;
        let carry_ref = &mut carry;
        let used_ref = &mut used;
        let stepped = add_step(left_limbs, right_limbs, step_output, next_ref, carry_ref, used_ref, cancel);
        let finished = match stepped { Ok(finished) => finished, Err(error) => return Err(error) };
        if finished { break; }
    }
    let finish_output = output;
    let completed = finish_add(finish_output, next, carry, used, max_bits, cancel);
    let natural = match completed { Ok(natural) => natural, Err(error) => return Err(error) };
    Ok(natural)
}
