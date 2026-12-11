use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource, VertexU64PropertyView as Full, PartialVertexU64PropertyView as Partial,
    directed_topology_schema_control_cost, vertex_u64_property_control_cost};
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost};
use super::cost;

/// 真实Source→全量→部分→probe，无动态支取；任何退出结束全部局部借用。
/// 时间O(m+n)，m为边数、n为顶点数，额外控制O(1)，无输入写入或回调。
/// 不另加取消观察，各生产构造器依自己的入口和分步合同处理。
fn run_borrowed(n: u64, sources: &[u64], targets: &[u64], full_values: &[u64], present: &[u8], partial_values: &[u64], token: CancellationToken<'_>) -> Result<()> {
    let source_result = DirectedGraphSource::new(n,sources,targets,token);
    let source = source_result?;
    let source_ref = &source;
    let full_result = Full::from_source(source_ref,full_values,token);
    let full = full_result?;
    let partial_result = Partial::from_source(source_ref,present,partial_values,token);
    let partial = partial_result?;
    let full_ref = &full;
    let partial_ref = &partial;
    let probed = probe(source_ref,full_ref,partial_ref);
    probed?;
    Ok(())
}

/// 只核真实绑定、两长度和非空首项可读；不签发业务历史或结构检查资格。
/// 无尾取消，两个原值分开弃置；O(1)，无申请或输入修改。
fn probe(source: &DirectedGraphSource<'_>, full: &Full<'_, '_, '_>, partial: &Partial<'_, '_, '_, '_>) -> Result<()> {
    let mut binding = full.check_source(source);
    binding?;
    binding = partial.check_source(source);
    binding?;
    let full_count = full.len();
    let partial_count = partial.len();
    let different = full_count != partial_count;
    if different { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let nonempty = full_count != 0;
    if nonempty {
        let domain = source.vertex_domain();
        let positioned = domain.position(0);
        let vertex = positioned?;
        let full_read = full.read(vertex);
        let full_value = full_read?;
        let partial_read = partial.read(vertex);
        let partial_value = partial_read?;
        let _ = full_value;
        let _ = partial_value;
    }
    Ok(())
}

/// 五个实际非重叠只读范围的完整验证入口，空范围允许共享地址。
///
/// B按四u64片及一u8片的真实长度受检核算，不按逻辑n裁短或省略缺省槽。
/// D=0，E=Ahost+max(C03E<u64>,G,C_property)，L=B+E，R=L-shortfall。
/// 本私有宿主先规划/new再业务取消，预算可能优先于取消；不是公开SDK合同。
/// helper退出后正常seal，再snapshot；失败保留业务错误，不声称动态存储释放。
/// 时间O(m+n)、额外O(1)，无支取/申请/回调/共享写，平台栈和OS/CRT另核。
pub fn round_trip(n: u64, sources: &[u64], targets: &[u64], full_values: &[u64], present: &[u8], partial_values: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<cost::Outcome> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_len = sources.len();
    let target_len = targets.len();
    let full_len = full_values.len();
    let present_len = present.len();
    let partial_len = partial_values.len();
    let word_size = size_of::<u64>();
    let marker_size = size_of::<u8>();
    let mut checked = checked_usize_to_u64(source_len);
    let mut numeric = checked.ok_or(size_error);
    let source_count = numeric?;
    checked = checked_usize_to_u64(target_len); numeric = checked.ok_or(size_error);
    let target_count = numeric?;
    checked = checked_usize_to_u64(full_len); numeric = checked.ok_or(size_error);
    let full_count = numeric?;
    checked = checked_usize_to_u64(present_len); numeric = checked.ok_or(size_error);
    let present_count = numeric?;
    checked = checked_usize_to_u64(partial_len); numeric = checked.ok_or(size_error);
    let partial_count = numeric?;
    checked = checked_usize_to_u64(word_size); numeric = checked.ok_or(size_error);
    let word_bytes = numeric?;
    checked = checked_usize_to_u64(marker_size); numeric = checked.ok_or(size_error);
    let marker_bytes = numeric?;
    checked = checked_add(source_count,target_count); numeric = checked.ok_or(size_error);
    let endpoint_elements = numeric?;
    checked = checked_add(full_count,partial_count); numeric = checked.ok_or(size_error);
    let property_elements = numeric?;
    checked = checked_add(endpoint_elements,property_elements); numeric = checked.ok_or(size_error);
    let word_elements = numeric?;
    checked = checked_mul(word_elements,word_bytes); numeric = checked.ok_or(size_error);
    let word_borrowed = numeric?;
    checked = checked_mul(present_count,marker_bytes); numeric = checked.ok_or(size_error);
    let mark_borrowed = numeric?;
    checked = checked_add(word_borrowed,mark_borrowed); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let c03e = numeric?;
    numeric = directed_topology_schema_control_cost();
    let g = numeric?;
    numeric = vertex_u64_property_control_cost();
    let c_property = numeric?;
    checked = const { cost::outer() }; numeric = checked.ok_or(size_error);
    let outer_cost = numeric?;
    let mut control = c03e;
    let mut larger = g > control;
    if larger { control = g; }
    larger = c_property > control;
    if larger { control = c_property; }
    checked = checked_add(outer_cost,control); numeric = checked.ok_or(size_error);
    control = numeric?;
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = created?;
    let run_result = run_borrowed(n,sources,targets,full_values,present,partial_values,token);
    let sealed = ledger.seal();
    sealed?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
