//! 精确左移完整编排；输出由调用者预先完成全部初始化。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, checked::checked_u64_to_usize};
use crate::{NaturalRef, NaturalCapacity, common::observe, shl_capacity::check_shl_output,
    shl_step::shl_step, shl_finish::finish_shl};

/// 在独占初始化输出上精确计算 value·2^shift，返回只借output的规范视图。
/// 输入规范、共享只读；整个output不与活输入重叠，len至少完整规划容量。
/// 入口取消→位界→数学许可→初始化长度→非零索引分解→有界主体→规范完成。
/// shift0仍复制；零任意shift均O(1)，不转换/遍历shift，不擦除输出尾部。
/// 非零shift=32q+r时O(q+n)时间/额外O(1)，n为输入字数；低q字本次实际写0，
/// 不依赖旧内容。主体每256字观察取消，完成至多额外写1字后由工厂观察。
/// 不分配、扩容或新增unsafe；索引关系失配为IIV，位界/转换超限为容量错。
/// Err无数学结果，编排结束owner且不消费半成品；成功不借输入/capacity/
/// token，无共享可写状态或公开续跑权限。机器界和递推见shl_step。
pub fn shl_natural<'out>(value: &NaturalRef<'_>, shift: u64, output: &'out mut [u32], capacity: &NaturalCapacity, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let preflight_view = &*output;
    let checked = check_shl_output(value, shift, preflight_view, capacity);
    let max_bits = match checked { Ok(max_bits) => max_bits, Err(error) => return Err(error) };
    let input = value.limbs();
    let n = input.len();
    let nonempty = n != 0;
    let mut body_end = 0_usize;
    let mut next = 0_usize;
    let mut carry = 0_u64;
    let mut used = 0_usize;
    let mut residual = 0_u32;
    if nonempty {
        let whole64 = shift / 32;
        let residual64 = shift % 32;
        let bad_residual = residual64 >= 32;
        if bad_residual { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        residual = residual64 as u32;
        let converted = checked_u64_to_usize(whole64);
        let whole = match converted { Some(whole) => whole, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
        let actual = output.len();
        let bad_whole = whole > actual;
        if bad_whole { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let remaining = actual - whole;
        let bad_source = n > remaining;
        if bad_source { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        body_end = whole + n;
        loop {
            let step_output = &mut *output;
            let next_ref = &mut next;
            let carry_ref = &mut carry;
            let used_ref = &mut used;
            let stepped = shl_step(input, step_output, whole, residual, body_end, next_ref, carry_ref, used_ref, cancel);
            let finished = match stepped { Ok(finished) => finished, Err(error) => return Err(error) };
            if finished { break; }
        }
    }
    let finish_output = output;
    let completed = finish_shl(finish_output, body_end, residual, carry, used, max_bits, cancel);
    let natural = match completed { Ok(natural) => natural, Err(error) => return Err(error) };
    Ok(natural)
}
