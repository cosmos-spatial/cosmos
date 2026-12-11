//! 旧查询实际基础接口、错误回调及size辅助函数的完整执行帧。

use cosmos_foundation::{Error, Result, error_new_control_cost, checked_usize_to_u64_control_cost,
    checked_u64_binary_control_cost};
use super::arithmetic::{frame, size};

#[derive(Clone, Copy)]
pub(super) struct Leaves {
    #[cfg(test)]
    pub error: Option<u64>,
    #[cfg(test)]
    pub capacity: Option<u64>,
    #[cfg(test)]
    pub size_of: Option<u64>,
    #[cfg(test)]
    pub base_convert: Option<u64>,
    #[cfg(test)]
    pub native_add: Option<u64>,
    #[cfg(test)]
    pub native_mul: Option<u64>,
    pub base_add: Option<u64>,
    pub base_mul: Option<u64>,
    pub ok_or_else: Option<u64>,
    pub size: Option<u64>,
}

/// 逐节点保留完整参数、局部和返回，不以内联或错误分支不常见为由删槽。
/// 函数项F由Rust语言保证为ZST；仍计实际capacity到Error.new回调链。
/// 所有操作受检，未知逐节点传播；固定项数下时间/辅助空间O(1)，无分配或共享状态。
pub(super) const fn compute() -> Leaves {
    let error = error_new_control_cost();
    let capacity = frame(&[(1,size::<Error>())],&[error]);
    let size_of = size::<usize>();
    let base_convert = checked_usize_to_u64_control_cost();
    #[cfg(test)]
    let native_add = cosmos_foundation::native_u64_checked_binary_control_cost();
    #[cfg(test)]
    let native_mul = cosmos_foundation::native_u64_checked_binary_control_cost();
    let base_add = checked_u64_binary_control_cost();
    let base_mul = checked_u64_binary_control_cost();
    let ok_or_else = frame(&[(1,size::<Option<u64>>()),(1,Some(0)),(1,size::<Result<u64>>()),(1,size::<Error>())],
        &[capacity]);
    let size = frame(&[(1,size::<usize>()),(1,size::<Option<u64>>()),(1,size::<Result<u64>>()),(1,size::<Error>())],
        &[size_of,base_convert,ok_or_else]);
    Leaves {
        #[cfg(test)] error,#[cfg(test)] capacity,#[cfg(test)] size_of,
        #[cfg(test)] base_convert,
        #[cfg(test)] native_add,#[cfg(test)] native_mul,
        base_add,base_mul,ok_or_else,size,
    }
}
