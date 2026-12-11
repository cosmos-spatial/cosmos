//! 固定空图的实际布局峰值；Pending 额外预留与物理存储分开。
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_schema::DirectedRenumberedGraphLayout;
use cosmos_memory::{BufferLayout, SharedControlLayout};

/// 返回 max(f+2o,f+c+extra)，其中 f 为完整空图块，o 为单元素 offsets 块。
/// extra=0 时为真实物理 D；本次 RED 固定只传 0。每项均由真实布局读取。
/// 任一布局或受检和失败原样返回容量错误；没有取得存储或账目责任。
/// 时间、控制空间 O(1)，精确整数，无共享写；不表示机器栈上界。
pub(in crate::renumbered_graph::terminal::contract) fn empty_stage_reserve_peak(extra: u64) -> Result<u64> {
    let graph_result = DirectedRenumberedGraphLayout::new(0, 0, 0, 0);
    let graph = match graph_result { Ok(matched_graph) => matched_graph, Err(error) => return Err(error) };
    let graph_ref = &graph;
    let final_layout = graph_ref.allocation_layout();
    let final_layout_ref = &final_layout;
    let offsets_result = BufferLayout::<u64>::for_capacity(1);
    let offsets = match offsets_result { Ok(matched_offsets) => matched_offsets, Err(error) => return Err(error) };
    let offset_layout_ref = &offsets;
    let control_result = SharedControlLayout::<u64>::for_type();
    let control = match control_result { Ok(matched_control) => matched_control, Err(error) => return Err(error) };
    let control_layout_ref = &control;
    let f = final_layout_ref.allocation_bytes();
    let o = offset_layout_ref.allocation_bytes();
    let c = control_layout_ref.allocation_bytes();
    let checked_offsets = o.checked_add(o);
    let twice_offsets = match checked_offsets {
        Some(matched_offsets) => matched_offsets,
        None => { let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); return Err(error); }
    };
    let checked_construct = f.checked_add(twice_offsets);
    let construct_peak = match checked_construct {
        Some(matched_construct) => matched_construct,
        None => { let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); return Err(error); }
    };
    let checked_base = f.checked_add(c);
    let publication_base = match checked_base {
        Some(matched_base) => matched_base,
        None => { let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); return Err(error); }
    };
    let checked_publication = publication_base.checked_add(extra);
    let publication_peak = match checked_publication {
        Some(matched_publication) => matched_publication,
        None => { let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); return Err(error); }
    };
    let publication_larger = publication_peak > construct_peak;
    let dynamic = if publication_larger { publication_peak } else { construct_peak };
    Ok(dynamic)
}
