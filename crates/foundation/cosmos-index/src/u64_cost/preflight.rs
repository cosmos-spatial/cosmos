//! Source 创建/长度及同一薄查询的账前静态支持；完整来源门槛先于投影。

use super::{arithmetic, leaves, query, source};
use super::leaves::Leaves;
use super::source::SourceCosts;

/// 返回 Source::new（含完整标准 len 链）、Source::len 及薄查询执行的控制上界。
///
/// 单位为字节，按实际 K 的完整类型计量；须在 const/inline const 中求值。
/// 完整 Leaves、Domain、Source 或任一必需支持未知、受检求和溢出时返回 None。
/// 返回值不包含运行期执行本 const 函数的辅助帧，也不含借入 keys、调用者长期
/// 对象、动态存储、ledger、完整 E0、机器栈或平台内部共享成本。
/// Source.new 采用原费用加完整标准 len 的保守上界，不声称紧界或修复旧费用。
/// K 仅要求隐含 Sized；不构造 K/Source/Domain/Position 或资源与认证凭据。
/// 时间和额外空间均为 O(1)，无分配、unsafe、回调、借用逃逸或共享状态。
pub const fn u64_source_preflight_control_cost<K>() -> Option<u64> {
    from_leaves::<K>(leaves::compute())
}

/// 完整取得上游来源；None 不能因投影只读 new/len 而被忽略。
/// 输入仅为内部数值描述，成功仍不授予来源身份或准入资格。
/// O(1)/O(1)，无分配或共享状态；不要求 Leaves 为 Copy/Clone。
const fn from_leaves<K>(input: Option<Leaves>) -> Option<u64> {
    let leaf = take_cost!(input);
    let source = source::compute::<K>(&leaf);
    let query = query::query_execution_control_cost(Some(leaf.error));
    let slice_len = slice_len_control_cost();
    project(source,query,slice_len)
}

/// 三项完整支持先成功，再对原 new 加完整 len；任一未知或溢出均失败。
/// 非负保守量 H+M+L 覆盖 H+max(M,L)；不使用饱和或默认零。
/// O(1)/O(1)，只消费费用值，无身份、分配、借用或共享状态。
const fn project(source: Option<SourceCosts>, query: Option<u64>, slice_len: Option<u64>) -> Option<u64> {
    let source = take_cost!(source);
    let query = take_cost!(query);
    let slice_len = take_cost!(slice_len);
    let new_complete = take_cost!(arithmetic::add(source.new,slice_len));
    Some(largest!(new_complete,source.len,query))
}

/// Rust 1.99.1 core/intrinsics/mod.rs:3235–3242 的具名终点参数和完整返回。
/// 只计实际 *const [u64] 与 usize 类型，不执行指针操作；尺寸失败返回 None。
/// 仅 const 规划，O(1)/O(1)，无分配、借用或共享状态。
const fn ptr_metadata_control_cost() -> Option<u64> {
    Some(total!(bytes!(*const [u64]),bytes!(usize)))
}

/// core/ptr/metadata.rs:100–102 的完整参数/返回及 ptr_metadata 子链。
/// 受检形成全部支持，未知或溢出返回 None；O(1)/O(1)，不调用 unstable API。
const fn metadata_control_cost() -> Option<u64> {
    Some(total!(bytes!(*const [u64]),bytes!(usize),take_cost!(ptr_metadata_control_cost())))
}

/// core/slice/mod.rs:116–118 的 &[u64]、隐式完整胖指针、usize 返回和 metadata。
/// 各类型分别取真实尺寸，不以引用/指针等宽或固定机器字数替代。
/// 受检覆盖三层完整链；未知或溢出返回 None。O(1)/O(1)，无指针操作或共享状态。
const fn slice_len_control_cost() -> Option<u64> {
    Some(total!(bytes!(&[u64]),bytes!(*const [u64]),bytes!(usize),take_cost!(metadata_control_cost())))
}

#[cfg(test)]
#[path = "contract/preflight.rs"]
mod support_contract;
#[cfg(test)]
#[path = "contract/preflight_gate.rs"]
mod gate_contract;
