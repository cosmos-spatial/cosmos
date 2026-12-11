//! 四个输入父的完整源码对象槽；循环复用峰值槽，互斥错误保留完整 Error。

use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use crate::{IntegerRef, IntegerSign, NaturalRef};
use super::arithmetic::{frame, size};

/// denominator/cancel；observed、zero、stage、staged、完整返回和 Error。
pub(super) const fn denominator(children: &[Option<u64>; 2]) -> Option<u64> {
    frame(&[(1,size::<i128>()),(1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),
        (1,size::<bool>()),(1,size::<ErrorStage>()),(1,size::<Option<ErrorStage>>()),(1,size::<Error>())], children)
}

/// magnitude/storage；array_view/output、四个 u128、三索引、两bool、字、重借、written、返回及 Error。
pub(super) const fn write(children: &[Option<u64>; 1]) -> Option<u64> {
    frame(&[(4,size::<u128>()),(2,size::<&mut [u32;4]>()),(2,size::<&mut [u32]>()),
        (3,size::<usize>()),(2,size::<bool>()),(1,size::<u32>()),(1,size::<Result<()>>()),
        (1,size::<Result<usize>>()),(1,size::<Error>())], children)
}

/// storage/used；full_view、完整 range/found、prefix、完整返回及 Error。
pub(super) const fn prefix(children: &[Option<u64>; 2]) -> Option<u64> {
    frame(&[(1,size::<&[u32;4]>()),(1,size::<usize>()),(2,size::<&[u32]>()),
        (1,size::<RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),
        (1,size::<Result<&[u32]>>()),(1,size::<Error>())], children)
}

/// value/storage/cancel；观察、符号与幅值中间值、写入/读取重借、各完整调用结果、绑定及返回。
/// natural 按值交给工厂；integer_created 原样返回，因此没有额外成功 IntegerRef 匹配槽。
pub(super) const fn bind(children: &[Option<u64>; 5]) -> Option<u64> {
    frame(&[(3,size::<i128>()),(2,size::<u128>()),(2,size::<&mut [u32;4]>()),(1,size::<&[u32;4]>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<bool>()),(1,size::<IntegerSign>()),
        (1,size::<Result<()>>()),(1,size::<Result<usize>>()),(1,size::<usize>()),
        (1,size::<Result<&[u32]>>()),(1,size::<&[u32]>()),(1,size::<Result<NaturalRef<'_>>>()),
        (1,size::<NaturalRef<'_>>()),(2,size::<Result<IntegerRef<'_>>>()),(1,size::<Error>())], children)
}
