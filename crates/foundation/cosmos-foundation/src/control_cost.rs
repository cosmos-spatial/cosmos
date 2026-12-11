//! 基础接口的完整源码对象控制帧；只描述具名调用，不替代机器栈/ABI/spill。
//!
//! 消费者须在 const/inline const 中组合费用；报价不包含运行期执行报价函数
//! 自身的辅助帧。所有返回值只是普通数值描述，不签发资源准入或认证。

use core::num::TryFromIntError;
use core::sync::atomic::{AtomicBool, Ordering};
use crate::{CancellationState, CancellationToken, Error, ErrorCode};

const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 完整父项和最深串行子链；任一未知、乘积或加法溢出均未知。
/// 先取 Option 再乘，故 0×None 仍失败；非主导 None 也不被 max 隐藏。
/// 时间 O(n+m)、空间 O(1)，n/m 为项数/子链数；无分配或共享状态。
const fn frame(terms: &[(u64, Option<u64>)], children: &[Option<u64>]) -> Option<u64> {
    let mut held = 0u64;
    let mut index = 0usize;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let product = match terms[index].0.checked_mul(value) { Some(value) => value, None => return None };
        held = match held.checked_add(product) { Some(value) => value, None => return None };
        index += 1;
    }
    let mut peak = 0u64;
    index = 0;
    while index < children.len() {
        let value = match children[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    held.checked_add(peak)
}

/// Error::new 的 ErrorCode 参数与完整 Error 返回控制费用。
/// 尺寸不可表示则 None；时间/空间 O(1)，无分配、借用或并发前件。
/// 仅供 const 消费，完整源码对象口径及非机器栈边界见本模块说明。
pub const fn error_new_control_cost() -> Option<u64> {
    frame(&[(1,size::<ErrorCode>()),(1,size::<Error>())],&[])
}

const fn atomic_load() -> Option<u64> {
    frame(&[(1,size::<&AtomicBool>()),(1,size::<Ordering>()),(1,size::<bool>())],&[])
}

/// CancellationToken::is_cancelled 的完整状态引用、分支及 AtomicBool.load 链。
/// 空 token 与实际共享状态两分支均覆盖；费用不观察或修改取消状态。
/// 任一必需尺寸不可表示则 None；时间/空间 O(1)，无分配或生命周期转移。
pub const fn cancellation_token_control_cost() -> Option<u64> {
    frame(&[(1,size::<CancellationToken<'_>>()),(1,size::<Option<&CancellationState>>()),
        (1,size::<&CancellationState>()),(1,size::<bool>())],&[atomic_load()])
}

/// State::token 的引用参数、完整 Some 表达式和直接 token 返回。
/// 共享引用只是浅复制；语言聚合不引入 Clone 或普通 Some 调用链。
/// 时间、额外空间 O(1)，无分配或共享状态；仅描述，不建立实际借用。
const fn token_from_state() -> Option<u64> {
    frame(&[(1,size::<&CancellationState>()),(1,size::<Option<&CancellationState>>()),
        (1,size::<CancellationToken<'_>>())],&[])
}

/// Token::empty 的完整 None 表达式和直接 token 返回。
/// 完整 Option 尺寸来自目标布局，不能将 None 当零大小或另猜判别位。
/// 时间、额外空间 O(1)，无分配、生命周期转移或共享状态。
const fn empty_token() -> Option<u64> {
    frame(&[(1,size::<Option<&CancellationState>>()),(1,size::<CancellationToken<'_>>())],&[])
}

/// CancellationState::token 和 CancellationToken::empty 两种形成方式的完整控制上界。
///
/// 必须在 const/inline const 中求值；严格保留两个形成父，任何必需尺寸或和
/// 不可表示均返回 None，包括非主导空分支。Some/None 的完整 Option 表达式
/// 和直接 token 返回分别计入，不借观察报价替代，不复制被引用的 State。
/// 不覆盖 State::new、request_cancel、is_cancelled、调用者的匹配/长期对象
/// 或运行期执行本报价的辅助帧；所得 Option 的运行期保留槽仍由消费者计量。
/// 时间、额外空间 O(1)，无分配、IO、借用、共享写或生命周期转移；不观察取消。
/// 返回值仅为字节数描述，不签发准入，也不代表机器栈/ABI/spill 或平台成本。
pub const fn cancellation_token_creation_control_cost() -> Option<u64> {
    frame(&[],&[token_from_state(),empty_token()])
}

const fn native_to_usize() -> Option<u64> {
    frame(&[(1,size::<u64>()),(1,size::<core::result::Result<usize,TryFromIntError>>())],&[])
}

const fn result_ok_usize() -> Option<u64> {
    frame(&[(1,size::<core::result::Result<usize,TryFromIntError>>()),(1,size::<Option<usize>>())],&[])
}

const fn native_to_u64() -> Option<u64> {
    frame(&[(1,size::<usize>()),(1,size::<core::result::Result<u64,TryFromIntError>>())],&[])
}

const fn result_ok_u64() -> Option<u64> {
    frame(&[(1,size::<core::result::Result<u64,TryFromIntError>>()),(1,size::<Option<u64>>())],&[])
}

/// checked_u64_to_usize 的完整 TryFrom Result、Result::ok 和包装父帧。
/// 费用 None 只表示描述不可表示，不表示某个业务输入转换失败。
/// 时间/空间 O(1)，无分配、借用或共享写；仅供 const 消费。
pub const fn checked_u64_to_usize_control_cost() -> Option<u64> {
    frame(&[(1,size::<u64>()),(1,size::<core::result::Result<usize,TryFromIntError>>()),
        (1,size::<Option<usize>>())],&[native_to_usize(),result_ok_usize()])
}

/// checked_usize_to_u64 的完整 TryFrom Result、Result::ok 和包装父帧。
/// 不以本机 usize/u64 等宽省略转换链；任一必需费用未知则 None。
/// 时间/空间 O(1)，无分配、借用或共享写；仅供 const 消费。
pub const fn checked_usize_to_u64_control_cost() -> Option<u64> {
    frame(&[(1,size::<usize>()),(1,size::<core::result::Result<u64,TryFromIntError>>()),
        (1,size::<Option<u64>>())],&[native_to_u64(),result_ok_u64()])
}

/// 当前原生 u64 checked_add/sub/mul 的两个参数和完整 Option 返回帧。
/// 三者同签名且无额外局部；不推广到除法、移位或其他算术族。
/// 尺寸未知则 None；时间/空间 O(1)，无分配、生命周期或并发前件。
pub const fn native_u64_checked_binary_control_cost() -> Option<u64> {
    frame(&[(2,size::<u64>()),(1,size::<Option<u64>>())],&[])
}

/// base checked_add/sub/mul 的同签名包装父帧加完整原生 checked 子链。
/// 所有必需项严格传播 None；不包含运行期调用本报价函数的求值成本。
/// 时间/空间 O(1)，无分配、生命周期或并发前件；仅供 const 消费。
pub const fn checked_u64_binary_control_cost() -> Option<u64> {
    frame(&[(2,size::<u64>()),(1,size::<Option<u64>>())],&[native_u64_checked_binary_control_cost()])
}

const fn ceil(native_binary: Option<u64>) -> Option<u64> {
    let bool_to_u64 = frame(&[(1,size::<bool>()),(1,size::<u64>())],&[]);
    frame(&[(5,size::<u64>()),(2,size::<bool>()),(1,size::<Option<u64>>())],
        &[bool_to_u64,native_binary])
}

/// checked_ceil_div 的完整 n/d、商/余数/增量、两个判定及 Option 返回帧。
/// bool→u64 与 checked_add 串行取 max；零除数和正常路径均覆盖。
/// 费用 None 是描述不可表示，与业务 d=0 分别处理；本叶不进入任何旧必需组。
/// 时间/空间 O(1)，无分配、生命周期或并发前件；仅供 const 消费。
pub const fn checked_ceil_div_control_cost() -> Option<u64> {
    ceil(native_u64_checked_binary_control_cost())
}

#[cfg(test)]
#[path = "control_cost_contract.rs"]
mod contract;
