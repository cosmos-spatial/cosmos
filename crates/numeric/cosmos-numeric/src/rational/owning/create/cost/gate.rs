//! 真实自由常量门禁；无运行期未知支持路径。

/// Some返回unit，None只在const求值中以固定标记拒绝；O(1)，无运行期存储。
pub(super) const fn require_creation_static_support(value: Option<u64>) {
    match value { Some(_) => (), None => panic!("NUMERIC_CREATION_STATIC_UNSUPPORTED") }
}
