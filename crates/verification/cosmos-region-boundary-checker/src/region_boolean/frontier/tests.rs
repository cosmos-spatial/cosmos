use super::*;
use crate::region_boolean::{LineArc, WORKING_SET_LIMIT, build_published_wire_network};
use cosmos_foundation::ErrorCode;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{DirectedContour, DirectedFragment, publish_integer_support};

pub(in crate::region_boolean) fn separate_triangles() -> crate::PublishedWireNetwork {
    let triangle = |x| {
        let [a, b, c] = [[x, 0], [x + 3, 0], [x, 2]];
        [[a, b], [b, c], [c, a]].map(|[start, end]| DirectedFragment::Segment { start, end })
    };
    let [left, right] = [triangle(0), triangle(10)];
    let outline = [&left, &right].map(|fragments| DirectedContour { fragments, closure: ContourClosure::Closed });
    let token = CancellationToken::empty();
    let support = publish_integer_support(&outline, token, 0).unwrap();
    build_published_wire_network(&support, token, 0).unwrap()
}

#[test]
fn swapping_two_complete_checked_faces_is_rejected_at_the_publication_slot() {
    let network = separate_triangles();
    let token = CancellationToken::empty();
    let ledger = ResourceLedger::new(network.support().borrowed_bytes().unwrap(), control_bytes().unwrap(),
        WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let execution = Execution { ledger: &ledger, cancel: token, domain: LineArc };
    let parts = execution.with_checked_frontier(&network, |face| Ok(face != 0), |checked| {
        assert_eq!(checked.faces().len(), 2);
        let mut writer = PartsWriter::new(&ledger, 2, token)?;
        let first = execution.prepare_face(checked.patch(0)?)?;
        let second = execution.prepare_face(checked.patch(1)?)?;
        // 两件都已独立通过局部严格检查。错误的是完整第二件占用第一件的发布槽。
        assert_eq!(writer.push(checked.patch(0)?, second, token).err().unwrap().code, ErrorCode::CandidateRejected);
        writer.push(checked.patch(0)?, first, token)?;
        let second = execution.prepare_face(checked.patch(1)?)?;
        writer.push(checked.patch(1)?, second, token)?;
        writer.prepare(checked.faces().iter().copied(), token)
    }).unwrap().finish(token).unwrap();
    assert_eq!((parts.part(0).unwrap().edge_count(), parts.part(1).unwrap().edge_count()), (3, 3));
}
