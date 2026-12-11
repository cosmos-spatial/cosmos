use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::Domain;
use crate::{DirectedGraphSource, VertexKind};
use super::{VertexU64PropertyView, PartialVertexU64PropertyView};

/// 比较实际非ZST内嵌顶点域，空域也以对象身份区别，同长/同值不能替代。
/// 当前Source独占内嵌Domain；将来改为共享/间接表示必须重审该前件。
/// 不同为ContractMismatch；O(1)，无重检、申请、输入写入或独立签发。
fn check_source_pair(actual: &DirectedGraphSource<'_>, expected: &DirectedGraphSource<'_>) -> Result<()> {
    let actual_domain = actual.vertex_domain();
    let expected_domain = expected.vertex_domain();
    let actual_ptr: *const Domain<VertexKind> = actual_domain;
    let expected_ptr: *const Domain<VertexKind> = expected_domain;
    let same = core::ptr::eq(actual_ptr, expected_ptr);
    if !same { Err(Error::new(ErrorCode::ContractMismatch)) } else { Ok(()) }
}

impl VertexU64PropertyView<'_, '_, '_> {
    /// 只核是否借住expected的真实顶点域；O(1)，空域同样拒外源，无副作用。
    pub fn check_source(&self, expected: &DirectedGraphSource<'_>) -> Result<()> {
        let actual = self.source;
        check_source_pair(actual, expected)
    }
}

impl PartialVertexU64PropertyView<'_, '_, '_, '_> {
    /// 只核是否借住expected的真实顶点域；O(1)，空域同样拒外源，无副作用。
    pub fn check_source(&self, expected: &DirectedGraphSource<'_>) -> Result<()> {
        let actual = self.source;
        check_source_pair(actual, expected)
    }
}
