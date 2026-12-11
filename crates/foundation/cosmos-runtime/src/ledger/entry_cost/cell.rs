//! 本机 Rust 1.99.1 的 Cell<Book> 显式标准调用链控制槽。
//!
//! 来源为本机随附 core/cell.rs 的 417/436/513/555/2334/2434 行、
//! core/mem/mod.rs 的 961 行及 intrinsics/mod.rs 的 2392/2403 行。
//! 指针转换、Copy 读取和具名 intrinsic 为合同原语终点，显式参数及返回
//! 仍完整计入；Book 为 Copy 且无资源 Drop，丢弃旧值不另有资源清理链。
//! 这里只取得类型尺寸，不执行裸指针或 unsafe 操作。标准实现变化须重新核链。

use core::cell::{Cell, UnsafeCell};

use super::super::Book;
use super::arithmetic::{maximum, size, sum};

pub(super) const fn unsafe_new() -> Option<u64> {
    sum(&[(1, size::<Book>()), (1, size::<UnsafeCell<Book>>() )])
}

pub(super) const fn cell_new() -> Option<u64> {
    sum(&[
        (1, size::<Book>()), (1, size::<UnsafeCell<Book>>()),
        (1, size::<Cell<Book>>()), (1, unsafe_new()),
    ])
}

pub(super) const fn unsafe_get() -> Option<u64> {
    sum(&[
        (1, size::<&UnsafeCell<Book>>()), (1, size::<*const UnsafeCell<Book>>()),
        (1, size::<*const Book>()), (1, size::<*mut Book>()),
    ])
}

pub(super) const fn cell_get() -> Option<u64> {
    sum(&[
        (1, size::<&Cell<Book>>()), (1, size::<*mut Book>()),
        (1, size::<Book>()), (1, unsafe_get()),
    ])
}

pub(super) const fn read_via_copy() -> Option<u64> {
    sum(&[(1, size::<*const Book>()), (1, size::<Book>())])
}

pub(super) const fn write_via_move() -> Option<u64> {
    sum(&[(1, size::<*mut Book>()), (1, size::<Book>()), (1, size::<()>())])
}

pub(super) const fn mem_replace() -> Option<u64> {
    sum(&[
        (1, size::<&mut Book>()), (3, size::<Book>()),
        (1, size::<*const Book>()), (1, size::<*mut Book>()),
        (1, maximum(&[read_via_copy(), write_via_move()])),
    ])
}

pub(super) const fn cell_replace() -> Option<u64> {
    sum(&[
        (1, size::<&Cell<Book>>()), (2, size::<Book>()),
        (1, size::<*mut Book>()), (1, size::<&mut Book>()),
        (1, maximum(&[unsafe_get(), mem_replace()])),
    ])
}

pub(super) const fn cell_set() -> Option<u64> {
    sum(&[
        (1, size::<&Cell<Book>>()), (2, size::<Book>()),
        (1, size::<()>()), (1, cell_replace()),
    ])
}
