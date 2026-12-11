use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_schema::DirectedGraphSource;
use super::{CheckedDirectedTopology, DirectedTopologyResult};

impl CheckedDirectedTopology<'_, '_, '_> {
    /// 核真实 Source 对象身份后，借出同一已检载荷；错源 ContractMismatch。
    /// 返回寿命绑定 self，不延长 Source 或 ledger；O(1)，无申请或写入。
    /// 本读取不授予发布资格，同值的其他 Source 不能替换当前绑定。
    pub fn packed_for<'a>(&'a self, expected: &DirectedGraphSource<'_>) -> Result<&'a [u64]> {
        let actual: *const DirectedGraphSource<'_> = self.source;
        let expected_ptr: *const DirectedGraphSource<'_> = expected;
        let same = core::ptr::eq(actual, expected_ptr);
        if !same { return Err(Error::new(ErrorCode::ContractMismatch)); }
        let owner_ref = &self.candidate;
        let packed = owner_ref.as_slice();
        Ok(packed)
    }
}

impl DirectedTopologyResult {
    /// 只读完整封存 CSR，slice 借当前结果；O(1)，无申请、取消或账目操作。
    /// 保持已检结构，不绑定原 Source 身份，不借出可写或持久裸地址权限。
    pub fn packed<'a>(&'a self) -> &'a [u64] {
        let owner_ref = &self.owner;
        let packed = owner_ref.as_slice();
        packed
    }
}
