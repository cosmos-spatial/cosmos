use super::*;
use crate::region_boolean::{
    WORKING_SET_LIMIT,
    polygon_sum::{
        blocks, control,
        tests::{p, unholed},
    },
};
use cosmos_foundation::ErrorCode;

#[test]
fn swaps_of_complete_child_rings_are_rejected_against_the_actual_pairs() {
    let a = [[0, 0], [4, 0], [4, 1], [1, 1], [1, 4], [0, 4]].map(p);
    let b = [[0, 0], [10, 0], [10, 2], [0, 2]].map(p);
    let inputs = [unholed(&a), unholed(&b)];
    let token = CancellationToken::empty();
    let ledger = ResourceLedger::new(
        control::borrowed(inputs, token, 0).unwrap(),
        control::fixed(0).unwrap(),
        WORKING_SET_LIMIT,
        WORKING_SET_LIMIT,
    )
    .unwrap();
    let blocks = [
        blocks::certify(inputs[0], 6, None, &ledger, token).unwrap(),
        blocks::certify(inputs[1], 4, None, &ledger, token).unwrap(),
    ];
    assert_eq!(
        (blocks[0].size().unwrap(), blocks[1].size().unwrap()),
        ([4, 12], [1, 4])
    );
    let correct = Draft::build(&blocks, &ledger, token)
        .unwrap()
        .verify(&blocks, token)
        .unwrap();
    let (vertices, ends) = correct.rings();
    assert_ne!(&vertices[..ends[0]], &vertices[ends[0]..ends[1]]);
    let mut altered = Draft::build(&blocks, &ledger, token).unwrap();
    let [a, b] = [ends[0], ends[1]];
    altered.vertices.as_mut_slice()[..b].rotate_left(a);
    altered.ends.as_mut_slice()[0] = b - a;
    assert_eq!(
        altered.verify(&blocks, token).err().unwrap().code,
        ErrorCode::CandidateRejected
    );
}
