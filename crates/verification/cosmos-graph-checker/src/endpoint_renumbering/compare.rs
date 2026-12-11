use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_schema::VertexKind;
use cosmos_index::{Domain, Position};

/// 先在真实新V解析期望、实际位置，再比较精确index；即使数字相同，
/// 外域位置仍ContractMismatch。不相等CandidateRejected，解析错保持。
/// O(1)时间/空间，无申请/写入；位置寿命由调用方保活，允许相同位置。
pub(super) fn compare_endpoint(new_vertices: &Domain<VertexKind>,
    expected: Position<'_,VertexKind>, actual: Position<'_,VertexKind>) -> Result<()> {
    let expected_resolved = new_vertices.resolve(expected);
    let expected_index = expected_resolved?;
    let actual_resolved = new_vertices.resolve(actual);
    let actual_index = actual_resolved?;
    let different = expected_index != actual_index;
    if different { return Err(Error::new(ErrorCode::CandidateRejected)); }
    Ok(())
}
