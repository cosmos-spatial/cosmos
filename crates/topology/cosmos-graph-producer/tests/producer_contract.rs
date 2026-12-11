//! 手列数组是合同 oracle；不调用第二个 CSR 构造器生成期望。

use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource as Source,DirectedTopologyCsrLayout as Layout};
use cosmos_graph_producer::build_directed_topology_csr as build;
use cosmos_memory::OwnedBuffer;

#[test]
fn hand_listed_multigraph_preserves_rows_endpoints_and_stable_occurrences() {
    let s=[2,0,2,2,0,3]; let t=[2,1,2,4,1,0];
    let source=Source::new(6,&s,&t,CancellationToken::empty()).unwrap();
    let layout=Layout::new(6,6).unwrap();
    let mut owner=OwnedBuffer::try_allocate(layout.allocation_layout()).unwrap();
    let mut loan=owner.loan();
    build(&source,&mut loan,CancellationToken::empty()).unwrap();
    assert_eq!(loan.len(),27);
    assert_eq!(loan.as_slice(),&[6,6,2,0,2,2,0,3,2,1,2,4,1,0,0,2,2,5,6,6,6,1,4,0,2,3,5]);
    assert_eq!(s,[2,0,2,2,0,3]); assert_eq!(t,[2,1,2,4,1,0]);
}

#[test]
fn red_same_source_order_is_green_through_real_producer() {
    let source=Source::new(1,&[0,0],&[0,0],CancellationToken::empty()).unwrap();
    let mut owner=OwnedBuffer::try_allocate(Layout::new(1,2).unwrap().allocation_layout()).unwrap();
    let mut loan=owner.loan();
    build(&source,&mut loan,CancellationToken::empty()).unwrap();
    assert_eq!(loan.as_slice(),&[1,2,0,0,0,0,0,2,0,1]);
}

#[test]
fn empty_and_only_isolated_vertices_keep_all_boundaries() {
    for (n,expected) in [(0,&[0,0,0][..]),(3,&[3,0,0,0,0,0][..])] {
        let source=Source::new(n,&[],&[],CancellationToken::empty()).unwrap();
        let mut owner=OwnedBuffer::try_allocate(Layout::new(n,0).unwrap().allocation_layout()).unwrap();
        let mut loan=owner.loan();
        build(&source,&mut loan,CancellationToken::empty()).unwrap();
        assert_eq!(loan.as_slice(),expected);
    }
}

#[test]
fn capacity_layout_and_entry_cancel_fail_before_old_output_changes() {
    let source=Source::new(1,&[0,0],&[0,0],CancellationToken::empty()).unwrap();
    let mut owner=OwnedBuffer::try_allocate(cosmos_memory::BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut loan=owner.loan(); loan.append(71).unwrap(); loan.append(72).unwrap();
    assert_eq!(build(&source,&mut loan,CancellationToken::empty()),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
    assert_eq!(loan.as_slice(),&[71,72]);
    let maximum=Source::new(u64::MAX,&[],&[],CancellationToken::empty()).unwrap();
    assert_eq!(build(&maximum,&mut loan,CancellationToken::empty()),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
    assert_eq!(loan.as_slice(),&[71,72]);
    let state=CancellationState::new(); state.request_cancel();
    assert_eq!(build(&maximum,&mut loan,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(loan.as_slice(),&[71,72]);
}

#[test]
fn complete_public_build_crosses_all_step_boundaries_with_independent_row_formula() {
    // 两轮各257条边：e的源为256-(e mod 257)，目标为e mod 257。
    // 因此每个顶点v恰有两边256-v、513-v，按输入顺序排列，行首为2v。
    // 这是直接的有限映射反解，不按计度/前缀/scatter重建第二个CSR。
    let mut sources=[0_u64;514];
    let mut targets=[0_u64;514];
    for edge in 0..514 {
        sources[edge]=(256-edge%257) as u64;
        targets[edge]=(edge%257) as u64;
    }
    let source=Source::new(257,&sources,&targets,CancellationToken::empty()).unwrap();
    let mut owner=OwnedBuffer::try_allocate(Layout::new(257,514).unwrap().allocation_layout()).unwrap();
    let mut loan=owner.loan();

    // 完整公开入口必须串行走完514次复制、257次前缀、514次反向回填及258次恢复；
    // 四个loop的首次step均为未完成，任何提前返回都不能满足下面的全列合同。
    build(&source,&mut loan,CancellationToken::empty()).unwrap();
    let packed=loan.as_slice();
    assert_eq!(packed.len(),1802);
    assert_eq!(&packed[..2],&[257,514]);
    for edge in 0..514 {
        assert_eq!(packed[2+edge],(256-edge%257) as u64,"完整源端点 e={edge}");
        assert_eq!(packed[516+edge],(edge%257) as u64,"完整目标端点 e={edge}");
    }
    for boundary in 0..=257 {
        assert_eq!(packed[1030+boundary],(2*boundary) as u64,"完整offset v={boundary}");
    }
    for vertex in 0..257 {
        assert_eq!(packed[1288+2*vertex],(256-vertex) as u64,"行首边 v={vertex}");
        assert_eq!(packed[1289+2*vertex],(513-vertex) as u64,"行尾边 v={vertex}");
    }
    println!("TG-RBF06B-01：完整build成功；n=257/m=514；copy/prefix/reverse/restore逻辑项=514/257/514/258；全部header/s/t/offsets/out符合独立两边行公式。");
}
