use super::{projection::Directory, selection::Selection};
use crate::{
    PublishedRegion, PublishedRegionGeometry,
    region_boolean::{Execution, Intersection, LineArc,
        tests::local_intersection::{disk, ledger, padded, rectangular_window}},
};
use cosmos_foundation::{CancellationToken, ErrorCode};

#[test]
fn local_intersection_projection_handoff_rejects_same_shape_displaced_owner() {
    let token = CancellationToken::empty();
    let board = padded(&[disk([0, 0], 8)]);
    let displaced = padded(&[disk([3, 0], 8)]);
    let shape = |region: &PublishedRegion| {
        (region.point_count(), region.edge_count(), region.walk_count(), region.component_count())
    };
    assert_eq!(shape(&board), shape(&displaced));
    let window = rectangular_window([-8, -8, 12, 8]);
    let inputs = [&board, &window];
    let foreign = [&displaced, &window];
    let donor_account = ledger(foreign);
    let other_account = ledger(foreign);
    let proposed = Selection::plan(foreign, &donor_account, token).unwrap().unwrap();
    let chosen = proposed.verify(foreign, token).unwrap();
    let directory = Directory::build(&chosen, token).unwrap();
    let source = directory.verify(&chosen, token).unwrap();
    assert_eq!(source.walk_counts(), [1, 1]);

    let donor = Execution { ledger: &donor_account, cancel: token, domain: LineArc };
    let other = Execution { ledger: &other_account, cancel: token, domain: LineArc };
    for (execution, pair) in [(&donor, inputs), (&other, foreign)] {
        let before = execution.ledger.snapshot();
        let mismatch = execution.adapt_local(pair, &source, |_, _| -> cosmos_foundation::Result<()> {
            panic!("错绑来源进入材料消费")
        });
        assert_eq!(mismatch.unwrap_err().code, ErrorCode::CandidateRejected);
        assert_eq!(execution.ledger.snapshot(), before);
    }

    let prepared = donor.adapt_local(foreign, &source, |a, b| donor.prepare_boolean(a, b, Intersection)).unwrap();
    drop(directory);
    drop(proposed);
    let result = prepared.finish(token).unwrap();
    assert_eq!(shape(&result), (2, 2, 1, 2));
    let PublishedRegionGeometry::Arc { h, .. } = result.edge(0).unwrap().geometry else { panic!("原圆弧丢失") };
    assert_eq!(h.numerator_limbs(), [3]);
    assert_eq!(h.denominator_limbs(), [1]);
}
