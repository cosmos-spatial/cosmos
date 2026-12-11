#![deny(unsafe_op_in_unsafe_fn)]

//! Windows x64/MSVC 的版本化 C 接口。跨语言内存和展开边界集中在 ffi。

#[cfg(not(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc")))]
compile_error!("COSMOS Bridge v1 只支持 Windows x64/MSVC");
#[cfg(not(panic = "unwind"))]
compile_error!("COSMOS Bridge v1 需要 panic=unwind");

mod abi;
mod allocations;
mod cancellation;
mod context;
mod display;
mod exact;
mod ffi;
mod grid;
mod material;
mod object;
mod parts;
mod rational;
mod query;
mod region;
mod status;
mod views;
