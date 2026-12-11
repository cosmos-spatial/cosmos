//! 验证专用 IAT 槽声明；刻意不带任何 #[link]，避免二次 dllimport。

use core::ffi::{c_int,c_uint,c_void};
#[repr(C)]
pub struct UcrtFile { _opaque:[u8;0] }
pub const NAMES:[&str;8]=["_query_new_mode","_get_errno","_set_errno","__acrt_iob_func","_lock_file","_fwrite_nolock","_fflush_nolock","_unlock_file"];

// Safety：精确 __imp_ 槽由本次普通 eager loader 在任何 Rust 代码前初始化，
// 验证宿主不允许 delay-load、IAT hook 或卸载；字段类型与八 cdecl ABI 一致。
unsafe extern "C" {
    #[link_name="__imp__query_new_mode"] pub static QUERY:unsafe extern "C" fn()->c_int;
    #[link_name="__imp__get_errno"] pub static GET:unsafe extern "C" fn(*mut c_int)->c_int;
    #[link_name="__imp__set_errno"] pub static SET:unsafe extern "C" fn(c_int)->c_int;
    #[link_name="__imp___acrt_iob_func"] pub static IOB:unsafe extern "C" fn(c_uint)->*mut UcrtFile;
    #[link_name="__imp__lock_file"] pub static LOCK:unsafe extern "C" fn(*mut UcrtFile);
    #[link_name="__imp__fwrite_nolock"] pub static WRITE:unsafe extern "C" fn(*const c_void,usize,usize,*mut UcrtFile)->usize;
    #[link_name="__imp__fflush_nolock"] pub static FLUSH:unsafe extern "C" fn(*mut UcrtFile)->c_int;
    #[link_name="__imp__unlock_file"] pub static UNLOCK:unsafe extern "C" fn(*mut UcrtFile);
}
