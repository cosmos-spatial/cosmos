//! 有理定宽分支的串行叶控制报价。

use core::{cmp::Ordering, iter::Rev, ops::RangeTo, slice::Iter};

use cosmos_foundation::{CancellationToken, Error, Result};

use crate::{IntegerRef, IntegerSign, NaturalRef, RationalRef, rational_arithmetic_operation::ArithmeticOperation};

use super::{arithmetic::{frame, size}, gcd_query, integer_query};

/// 计入定宽分派、至多四字装入、定宽 Euclid、准确前缀写回和规范工厂。
/// 外层四则预检与调用方活跃的借用及有理槽单独由消费者报价。
/// 串行子调用取最大，未知及溢出逐项传播。此报价不代替机器栈核验。
pub const fn rational_word_arithmetic_control_cost() -> Option<u64> {
    let natural = super::natural_representation_control_cost();
    let integer = integer_query::integer_representation_control_cost();
    let gcd_inputs = gcd_query::inputs();
    let write = gcd_query::parents(&gcd_inputs)[8];
    let load = frame(&[
        (1, size::<&[u32]>()), (1, size::<Iter<'_, u32>>()), (1, size::<Rev<Iter<'_, u32>>>()),
        (1, size::<Option<&u32>>()), (1, size::<&u32>()), (1, size::<u32>()), (3, size::<u128>()),
    ], &[]);
    let signed = frame(&[
        (4, size::<IntegerSign>()), (2, size::<(IntegerSign, IntegerSign)>()),
        (4, size::<u128>()), (2, size::<&u128>()), (1, size::<Ordering>()),
        (1, size::<(IntegerSign, u128)>()),
    ], &[]);
    let gcd = frame(&[
        (1, size::<CancellationToken<'_>>()), (8, size::<u128>()), (5, size::<u64>()),
        (2, size::<(u128, u128)>()), (2, size::<(u64, u64)>()), (6, size::<bool>()),
        (2, size::<Result<()>>()), (1, size::<Result<u128>>()), (1, size::<Error>()),
    ], &[gcd_inputs.old.observe]);
    frame(&[
        (2, size::<&RationalRef<'_, '_>>()), (2, size::<&IntegerRef<'_>>()),
        (4, size::<&NaturalRef<'_>>()), (6, size::<&[u32]>()), (4, size::<&mut [u32]>()),
        (1, size::<ArithmeticOperation>()), (1, size::<CancellationToken<'_>>()),
        (12, size::<u128>()), (6, size::<IntegerSign>()), (5, size::<bool>()),
        (1, size::<(IntegerSign, u128)>()), (1, size::<(IntegerSign, u128, u128)>()),
        (1, size::<Result<u128>>()), (2, size::<Result<usize>>()), (2, size::<usize>()),
        (2, size::<RangeTo<usize>>()), (2, size::<NaturalRef<'_>>()), (2, size::<Result<NaturalRef<'_>>>()),
        (1, size::<IntegerRef<'_>>()), (1, size::<Result<IntegerRef<'_>>>()),
        (1, size::<RationalRef<'_, '_>>()), (1, size::<Result<RationalRef<'_, '_>>>()),
        (1, size::<Error>()),
    ], &[natural, integer, write, load, signed, gcd])
}
