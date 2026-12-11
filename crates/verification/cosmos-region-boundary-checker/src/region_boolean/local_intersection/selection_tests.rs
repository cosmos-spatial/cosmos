use super::enclose;
use crate::region_boolean::tests::local_intersection::rectangular_window;
use cosmos_foundation::{CancellationState, ErrorCode};

#[test]
fn local_intersection_observes_cancellation_between_enclosure_edges() {
    let input = rectangular_window([0, 0, 10, 10]);
    let cancel = CancellationState::new();
    let mut visited = 0;
    let edges = (0..input.edge_count()).inspect(|&edge| {
        visited += 1;
        if edge == 1 { cancel.request_cancel(); }
    });
    assert_eq!(enclose(&input, edges, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(visited, 2);
}
