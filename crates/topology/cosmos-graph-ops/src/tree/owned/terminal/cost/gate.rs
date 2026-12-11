/// 静态支持失败只在真实const语境拒绝，不提供运行期退路。
pub(super) const fn require_supported(value:Option<u64>)->u64{match value{Some(value)=>value,None=>panic!("SOURCE_TREE_ENTRY_STATIC_UNSUPPORTED")}}
