//! 逐帧计算整数、取消和受检读取叶链；完整参数/局部/返回均保留。

use cosmos_foundation::{CancellationToken, Error, Result, error_new_control_cost,
    cancellation_token_control_cost, checked_u64_to_usize_control_cost,
    checked_usize_to_u64_control_cost, native_u64_checked_binary_control_cost,
    checked_u64_binary_control_cost};

pub(crate) struct Leaves {
    pub error: u64,
    pub observe: u64,
    pub token: u64,
    pub read: u64,
    pub to_usize: u64,
    pub to_u64: u64,
    pub count: u64,
    pub base_to_usize: u64,
    pub base_to_u64: u64,
    pub base_add: u64,
    pub native_add: u64,
}

/// S(T)均为实际完整类型；这里只在inline const求值时执行。
pub(crate) const fn compute() -> Option<Leaves> {
    // 六基础叶逐个受检；完整十一字段门槛不因下层消费者只读部分字段而缩减。
    let error = take_cost!(error_new_control_cost());
    let token = take_cost!(cancellation_token_control_cost());
    let observe = total!(bytes!(CancellationToken<'_>), bytes!(bool), bytes!(Result<()>),
        bytes!(Error), largest!(token,error));
    let get = total!(bytes!(&[u64]), bytes!(usize), bytes!(Option<&u64>));
    let read = total!(bytes!(&[u64]), bytes!(usize), bytes!(Option<&u64>), bytes!(u64),
        bytes!(Result<u64>), bytes!(Error), largest!(get,error));

    let base_to_usize = take_cost!(checked_u64_to_usize_control_cost());
    let base_to_u64 = take_cost!(checked_usize_to_u64_control_cost());
    let to_usize = total!(bytes!(u64),bytes!(Option<usize>),bytes!(usize),
        bytes!(Result<usize>),bytes!(Error),largest!(base_to_usize,error));
    let to_u64 = total!(bytes!(usize),bytes!(Option<u64>),bytes!(u64),
        bytes!(Result<u64>),bytes!(Error),largest!(base_to_u64,error));
    let native_add = take_cost!(native_u64_checked_binary_control_cost());
    let base_add = take_cost!(checked_u64_binary_control_cost());
    let count = total!(bytes!(u64),bytes!(Option<u64>),bytes!(u64),
        bytes!(Result<u64>),bytes!(Error),largest!(base_add,error));
    Some(Leaves { error,observe,token,read,to_usize,to_u64,count,base_to_usize,base_to_u64,base_add,native_add })
}
