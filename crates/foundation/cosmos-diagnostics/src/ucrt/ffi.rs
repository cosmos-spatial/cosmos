//! SDK 10.0.26100.0 的八个 cdecl ABI；内部成本属于具名平台受信边界。

use core::ffi::{c_int, c_uint, c_void};

/// opaque FILE 只通过 raw pointer 传递；从不解引用、造 Rust 引用或关闭。
#[repr(C)]
pub(crate) struct UcrtFile {
    _opaque: [u8; 0],
}

// Safety：Windows x64 SDK 的 int/unsigned int/size_t/void*/FILE* 签名逐项对应；
// 仅链接普通动态 Release ucrt，最终八导入和实际生产调用另由产物门禁核证。
#[link(name = "ucrt", kind = "dylib")]
unsafe extern "C" {
    pub(crate) fn _query_new_mode() -> c_int;
    pub(crate) fn _get_errno(value: *mut c_int) -> c_int;
    pub(crate) fn _set_errno(value: c_int) -> c_int;
    pub(crate) fn __acrt_iob_func(index: c_uint) -> *mut UcrtFile;
    pub(crate) fn _lock_file(stream: *mut UcrtFile);
    pub(crate) fn _fwrite_nolock(buffer: *const c_void, size: usize, count: usize, stream: *mut UcrtFile) -> usize;
    pub(crate) fn _fflush_nolock(stream: *mut UcrtFile) -> c_int;
    pub(crate) fn _unlock_file(stream: *mut UcrtFile);
}
