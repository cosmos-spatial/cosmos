//! 独占五段的精确形状、不重叠写入及失配原状保持。

use cosmos_foundation::{Error, ErrorCode};
use cosmos_graph_schema::DirectedTopologyCsrLayout as Layout;

#[test]
fn split_exact_initialized_block_into_five_nonoverlapping_segments() {
    let layout = Layout::new(3,2).unwrap();
    let mut packed = [9; 12];
    {
        let (header,sources,targets,offsets,out) = layout.split_initialized_mut(&mut packed).unwrap();
        assert_eq!([header.len(),sources.len(),targets.len(),offsets.len(),out.len()],[2,2,2,4,2]);
        header.fill(10); sources.fill(11); targets.fill(12); offsets.fill(13); out.fill(14);
    }
    assert_eq!(packed,[10,10,11,11,12,12,13,13,13,13,14,14]);
    let mut empty = [8; 3];
    let (h,s,t,o,e) = Layout::new(0,0).unwrap().split_initialized_mut(&mut empty).unwrap();
    assert_eq!([h.len(),s.len(),t.len(),o.len(),e.len()],[2,0,0,1,0]);
    h[0]=0; h[1]=0; o[0]=0;
    assert_eq!(empty,[0,0,0]);
}

#[test]
fn short_long_and_isolated_layouts_have_exact_bounded_split() {
    let layout = Layout::new(0,0).unwrap();
    for len in [0,1,2,4] {
        let mut words = [7; 4];
        let error = layout.split_initialized_mut(&mut words[..len]).err().unwrap();
        assert_eq!(error,Error::new(ErrorCode::CandidateRejected));
        assert_eq!(words,[7;4]);
    }
    let mut words = [0; 6];
    let (_,s,t,o,e) = Layout::new(3,0).unwrap().split_initialized_mut(&mut words).unwrap();
    assert!(s.is_empty() && t.is_empty() && e.is_empty());
    assert_eq!(o.len(),4);
}
