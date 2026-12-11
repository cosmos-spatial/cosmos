//! 账目三个入口及错误/受检加法子链的完整帧；规则对应任务包 §7.1。

use core::cell::Cell;

use cosmos_foundation::{Error, Result};
pub(super) use cosmos_foundation::{error_new_control_cost as error_new,
    checked_u64_binary_control_cost as base_add};
#[cfg(test)]
pub(super) use cosmos_foundation::native_u64_checked_binary_control_cost as native_add;
use crate::{LedgerSnapshot, LedgerState, ResourceLedger};

use super::super::Book;
use super::{arithmetic::{maximum, size, sum}, cell};

pub(super) const fn error_closure() -> Option<u64> {
    // 无捕获环境为 ZST，但返回的完整 Error 仍保留。
    sum(&[(1, size::<()>()), (1, size::<Error>()), (1, error_new())])
}

pub(super) const fn ok_or_else() -> Option<u64> {
    sum(&[
        (1, size::<Option<u64>>()), (1, size::<()>()), (1, size::<u64>()),
        (2, size::<Error>()), (1, size::<Result<u64>>()), (1, error_closure()),
    ])
}

pub(super) const fn new() -> Option<u64> {
    sum(&[
        (4, size::<u64>()), (1, size::<Result<ResourceLedger>>()), (1, size::<Error>()),
        (1, size::<u64>()), (1, size::<Option<u64>>()), (1, size::<Result<u64>>()),
        (3, size::<bool>()), (1, size::<LedgerState>()),
        (1, size::<Book>()), (1, size::<Cell<Book>>()), (1, size::<ResourceLedger>()),
        (1, maximum(&[base_add(), ok_or_else(), error_new(), cell::cell_new()])),
    ])
}

pub(super) const fn snapshot() -> Option<u64> {
    sum(&[
        (1, size::<&ResourceLedger>()), (2, size::<LedgerSnapshot>()),
        (1, size::<Book>()), (1, cell::cell_get()),
    ])
}

pub(super) const fn seal() -> Option<u64> {
    sum(&[
        (1, size::<&ResourceLedger>()), (1, size::<Result<()>>()), (1, size::<Error>()),
        (1, size::<Book>()), (2, size::<LedgerState>()), (5, size::<bool>()),
        (1, maximum(&[cell::cell_get(), error_new(), cell::cell_set()])),
    ])
}

pub(super) const fn extend_preparation() -> Option<u64> {
    sum(&[
        (1, size::<&ResourceLedger>()), (1, size::<Book>()), (1, size::<LedgerState>()),
        (7, size::<u64>()), (1, size::<Option<u64>>()), (1, size::<Result<u64>>()),
        (8, size::<bool>()), (1, size::<Result<()>>()), (1, size::<Error>()),
        (1, maximum(&[cell::cell_get(), cell::cell_set(), error_new(), base_add(), ok_or_else()])),
    ])
}
