/// 双排列端点消费者实际需要的两条完整只读链，单位字节。
/// 无状态、owner或资格；不包括映射构造、位图、存储或调用者父帧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PermutationReadSupportCosts {
    /// 同时核真实旧/新域身份，包含空域。
    pub check_domains: u64,
    /// 真实旧位置经q映射为真实新域位置。
    pub to_new: u64,
}
