use crate::ucrt::api::{Backend, Ucrt};
use super::{arithmetic::frame, frames, standard};

pub(crate) const fn children<B: Backend>() -> [Option<u64>;11] {
    let f = frames::ffi();
    [standard::len(), frames::adapter::<B>(f[0]), frames::adapter::<B>(f[1]),
     frames::adapter::<B>(f[2]), frames::adapter::<B>(f[3]), standard::is_null(),
     standard::as_ptr(), standard::cast_void(),
     frame(&[(1,frames::acquire::<B>())],&[frames::adapter::<B>(f[4])]),
     frame(&[(1,frames::emit::<B>())],&[frames::adapter::<B>(f[5]),frames::adapter::<B>(f[6])]),
     frame(&[(1,frames::drop_guard::<B>())],&[frames::adapter::<B>(f[7])])]
}

/// 完整固定 Rust 控制费用；只在 const/inline const 中组合消费。
///
/// 父项全计、串行子链取峰值，任何非主导 None 或乘加溢出均返回 None。
/// 不含借用字节、CRT 内部共享成本或机器栈/ABI/spill；不签发准入。
/// 固定项数，时间和额外空间 O(1)，无运行分配/锁/IO/状态。
pub const fn stderr_backend_control_cost() -> Option<u64> {
    frame(&[(1,frames::public()),(1,frames::worker::<Ucrt>())],&children::<Ucrt>())
}
