use cosmos_foundation::{Error, ErrorCode, Result};
use super::DirectedTopologyCsrLayout;

impl DirectedTopologyCsrLayout {
    /// 将精确长度的全初始化独占块按唯一布局拆为 header/s/t/offsets/out。
    ///
    /// 长度失配返回 CandidateRejected，且不写入；私有起点与工厂事实矛盾
    /// 返回 IIV。成功五片覆盖原块且两两不交叠，寿命仅绑定 packed。
    /// 不检查 CSR 内容、不取得 owner 或认证资格。时间/额外空间 O(1)，
    /// 无分配、回调或几何近似；调用期独占 packed，不产生共享可写别名。
    pub fn split_initialized_mut<'p>(&self, packed: &'p mut [u64]) -> Result<(
        &'p mut [u64], &'p mut [u64], &'p mut [u64], &'p mut [u64], &'p mut [u64],
    )> {
        let expected = self.element_count();
        let actual = packed.len();
        let invalid = actual != expected;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let out_split = packed.split_at_mut_checked(self.out_edges_start);
        let Some(out_pair) = out_split else {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        };
        let (before_out, out_edges) = out_pair;
        let offset_split = before_out.split_at_mut_checked(self.offsets_start);
        let Some(offset_pair) = offset_split else {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        };
        let (before_offsets, offsets) = offset_pair;
        let target_split = before_offsets.split_at_mut_checked(self.target_start);
        let Some(target_pair) = target_split else {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        };
        let (before_targets, targets) = target_pair;
        let header_split = before_targets.split_at_mut_checked(2);
        let Some(header_pair) = header_split else {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        };
        let (header, sources) = header_pair;
        let assembled = (header, sources, targets, offsets, out_edges);
        Ok(assembled)
    }
}
