//! 完整源码对象 H；FFI 只描述两侧边界，不把 CRT 平台内部费用填零。

use core::ffi::{c_int, c_uint, c_void};
use crate::{StderrOutcome, ucrt::{api::{Backend, Ucrt}, ffi::UcrtFile, locked::LockedFile}};
use super::arithmetic::{frame, size as s};

pub(crate) const fn public() -> Option<u64> {
    frame(&[(1,s::<&[u8]>()),(1,s::<Ucrt>()),(1,s::<&mut Ucrt>()),(2,s::<StderrOutcome>())],&[])
}
pub(crate) const fn worker<B: Backend>() -> Option<u64> {
    frame(&[(1,s::<&[u8]>()),(1,s::<&mut B>()),(1,s::<usize>()),(4,s::<c_int>()),(5,s::<bool>()),
        (1,s::<*mut c_int>()),(1,s::<*mut UcrtFile>()),(1,s::<*const u8>()),(1,s::<*const c_void>()),
        (1,s::<LockedFile<'_,B>>()),(1,s::<&mut LockedFile<'_,B>>()),(2,s::<StderrOutcome>())],&[])
}
pub(crate) const fn acquire<B: Backend>() -> Option<u64> {
    frame(&[(1,s::<&mut B>()),(1,s::<*mut UcrtFile>()),(2,s::<LockedFile<'_,B>>())],&[])
}
pub(crate) const fn emit<B: Backend>() -> Option<u64> {
    frame(&[(1,s::<&mut LockedFile<'_,B>>()),(1,s::<*const c_void>()),(2,s::<usize>()),
        (1,s::<&mut B>()),(1,s::<*mut UcrtFile>()),(1,s::<c_int>()),(2,s::<bool>()),(1,s::<StderrOutcome>())],&[])
}
pub(crate) const fn drop_guard<B: Backend>() -> Option<u64> {
    frame(&[(1,s::<&mut LockedFile<'_,B>>()),(1,s::<&mut B>()),(1,s::<*mut UcrtFile>()),(1,s::<()>())],&[])
}
pub(crate) const fn ffi() -> [Option<u64>;8] {
    [s::<c_int>(), frame(&[(1,s::<*mut c_int>()),(1,s::<c_int>())],&[]),
     frame(&[(2,s::<c_int>())],&[]), frame(&[(1,s::<c_uint>()),(1,s::<*mut UcrtFile>())],&[]),
     frame(&[(1,s::<*mut UcrtFile>()),(1,s::<()>())],&[]),
     frame(&[(1,s::<*const c_void>()),(3,s::<usize>()),(1,s::<*mut UcrtFile>())],&[]),
     frame(&[(1,s::<*mut UcrtFile>()),(1,s::<c_int>())],&[]),
     frame(&[(1,s::<*mut UcrtFile>()),(1,s::<()>())],&[])]
}
pub(crate) const fn adapter<B: Backend>(boundary: Option<u64>) -> Option<u64> {
    frame(&[(1,s::<&mut B>()),(2,boundary)],&[])
}
