//! Rust 1.99.1 len/as_ptr/cast/is_null 到 metadata/intrinsic 的完整具名链。

use core::ffi::c_void;
use crate::ucrt::ffi::UcrtFile;
use super::arithmetic::{frame, size as s};

pub(crate) const fn ptr_meta() -> Option<u64> { frame(&[(1,s::<*const [u8]>()),(1,s::<usize>())],&[]) }
pub(crate) const fn metadata() -> Option<u64> { frame(&[(1,s::<*const [u8]>()),(1,s::<usize>())],&[ptr_meta()]) }
pub(crate) const fn len() -> Option<u64> { frame(&[(1,s::<&[u8]>()),(1,s::<*const [u8]>()),(1,s::<usize>())],&[metadata()]) }
pub(crate) const fn as_ptr() -> Option<u64> { frame(&[(1,s::<&[u8]>()),(1,s::<*const [u8]>()),(1,s::<*const u8>())],&[]) }
pub(crate) const fn cast_void() -> Option<u64> { frame(&[(1,s::<*const u8>()),(1,s::<*const c_void>())],&[]) }
pub(crate) const fn cast_const() -> Option<u64> { frame(&[(1,s::<*mut UcrtFile>()),(1,s::<*const UcrtFile>())],&[]) }
pub(crate) const fn cast_unit() -> Option<u64> { frame(&[(1,s::<*const u8>()),(1,s::<*const ()>())],&[]) }
pub(crate) const fn transmute() -> Option<u64> { frame(&[(1,s::<*const ()>()),(1,s::<usize>())],&[]) }
pub(crate) const fn addr() -> Option<u64> { frame(&[(1,s::<*const u8>()),(1,s::<*const ()>()),(1,s::<usize>())],&[cast_unit(),transmute()]) }
pub(crate) const fn runtime_arm() -> Option<u64> { frame(&[(1,s::<*const u8>()),(1,s::<usize>()),(1,s::<bool>())],&[addr()]) }
pub(crate) const fn select() -> Option<u64> { frame(&[(1,s::<(*const u8,)>()),(2,s::<()>()),(1,s::<bool>())],&[runtime_arm()]) }
pub(crate) const fn const_null() -> Option<u64> { frame(&[(1,s::<*const UcrtFile>()),(1,s::<*const u8>()),(1,s::<(*const u8,)>()),(2,s::<()>()),(1,s::<bool>())],&[select()]) }
pub(crate) const fn is_null() -> Option<u64> { frame(&[(1,s::<*mut UcrtFile>()),(1,s::<*const UcrtFile>()),(1,s::<bool>())],&[cast_const(),const_null()]) }
