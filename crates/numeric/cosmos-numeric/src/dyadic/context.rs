use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

use super::{DyadicInterval, integer::Value, storage::Storage};

/// 一次独占求值的精度和账目。所有端点都是整数幅值乘同一格距 2^-fraction_bits。
/// 内联幅值计在调用路径的固定控制中，较宽幅值在申请前计入同一账目。
/// 本上下文消费的区间须由同一份 ResourceLedger 计量。小数位数检查只确认格距，
/// 调用者负责保证账目归属。普通 SDK 每轮只建一个上下文并在本轮内消费全部区间。
pub struct DyadicContext<'l, 'c> {
    pub(super) ledger: &'l ResourceLedger,
    pub(super) cancel: CancellationToken<'c>,
    pub(super) bits: u64,
}

impl<'l, 'c> DyadicContext<'l, 'c> {
    pub fn new(fraction_bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { ledger, cancel, bits: fraction_bits }
    }

    pub fn fraction_bits(&self) -> u64 { self.bits }

    pub(super) fn observe(&self) -> Result<()> {
        if self.cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
    }
}

pub(super) fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
pub(super) fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }

/// 数值调用的固定控制预算。领域调用者另计同时活跃的输入、结果和领域栈帧。
/// 无递归。交错和迭代最多持有数个区间，通用乘法最多持有四组未缩位的积，
/// 求根、除法最多各自活跃一组商余或平方根暂存。按这些路径的并存上界累计。
pub fn dyadic_control_bytes() -> Option<u64> {
    use crate::{
        natural_addition_control_cost, natural_division_control_cost, natural_left_shift_control_cost,
        natural_multiplication_control_cost, natural_representation_control_cost,
        natural_square_root_control_cost, natural_subtraction_control_cost,
    };
    let frames = size_of::<(
        [DyadicContext<'_, '_>; 8], [DyadicInterval<'_>; 24], [Value<'_>; 40],
        [Storage<'_>; 24], [crate::NaturalRef<'_>; 30], [crate::NaturalCapacity; 18],
        [Result<Value<'_>>; 16], [Result<DyadicInterval<'_>>; 16], [usize; 50], [u64; 40],
    )>() as u64;
    [natural_addition_control_cost(), natural_division_control_cost(), natural_left_shift_control_cost(),
        natural_multiplication_control_cost(), natural_representation_control_cost(),
        natural_square_root_control_cost(), natural_subtraction_control_cost()]
        .into_iter().try_fold(frames, |n, leaf| n.checked_add(leaf?))
}
