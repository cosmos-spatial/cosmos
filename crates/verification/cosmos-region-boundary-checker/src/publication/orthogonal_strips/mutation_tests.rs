use super::{adapt, prepare, publish_candidate};
use crate::{PublishedRegion, arrangement_components_fixture::TOKEN, event_merge_support::{Spec, fragments, line},
    publish_raw_directed_region};
use cosmos_foundation::ErrorCode;
use cosmos_intersection::{ContourClosure::Closed, ContourInput};
use cosmos_runtime::ResourceLedger;

fn rect(x: i32, y: i32, u: i32, v: i32) -> [Spec; 4] {
    [line([0, 1, -y], [x, y], [u, y]), line([1, 0, -u], [u, y], [u, v]),
        line([0, 1, -v], [u, v], [x, v]), line([1, 0, -x], [x, v], [x, y])]
}

fn publish<const N: usize>(specs: [Spec; N]) -> PublishedRegion {
    fragments(specs, |edges| {
        let contours = edges.chunks_exact(4).map(|fragments| ContourInput { fragments, closure: Closed })
            .collect::<Vec<_>>();
        publish_raw_directed_region(&contours, TOKEN).unwrap()
    })
}

fn pair() -> [PublishedRegion; 2] {
    let [a, b] = [rect(1, 0, 3, 10), rect(5, 0, 8, 10)];
    let [c, d] = [rect(0, 1, 9, 3), rect(0, 6, 9, 9)];
    [publish(core::array::from_fn::<_, 8, _>(|i| [a, b][i / 4][i % 4])),
        publish(core::array::from_fn::<_, 8, _>(|i| [c, d][i / 4][i % 4]))]
}

#[test]
fn orthogonal_strips_rejects_consistent_omission_and_cross_binding() {
    let [a, b] = pair();
    let fewer = publish(rect(1, 0, 3, 10));
    let [px, py] = [rect(1, 0, 4, 10), rect(5, 0, 8, 10)];
    let same_count = publish(core::array::from_fn::<_, 8, _>(|i| [px, py][i / 4][i % 4]));
    let control = super::control_bytes().unwrap();
    let ledger = ResourceLedger::new(0, control, 1 << 20, 1 << 20).unwrap();
    for (alien, count) in [(&fewer, 2), (&same_count, 4)] {
        let candidate = adapt([alien, &b], &ledger, TOKEN).unwrap().unwrap();
        assert_eq!(candidate.walks, count);
        // 目录本身有效，漏掉的岛和来自等长异表的边只能由正确绑定的两份输入排除。
        let result = publish_candidate([&a, &b], candidate, &ledger, TOKEN, |_| {});
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
    }
}

#[test]
fn orthogonal_strips_rejects_frozen_component_edit() {
    let [a, b] = pair();
    let control = super::control_bytes().unwrap();
    let ledger = ResourceLedger::new(0, control, 1 << 20, 1 << 20).unwrap();
    let result = prepare([&a, &b], &ledger, TOKEN, |words| {
        let first_edge = words[16] as usize;
        words[first_edge + 5] = 1;
    });
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
}

#[test]
fn orthogonal_strips_rejects_too_narrow_circle_enclosure() {
    use crate::event_merge_support::arc;
    use cosmos_intersection::ArcDirection::Counterclockwise;
    use cosmos_region_boundary::{orthogonal_strips::candidate, window_clip::ClipRational as Q};

    let [a, b, c, d] = rect(1, 0, 3, 10);
    let [e, f] = [
        arc([13, 3, 4], [15, 3], [11, 3], Counterclockwise),
        arc([13, 3, 4], [11, 3], [15, 3], Counterclockwise),
    ];
    let a = fragments([a, b, c, d, e, f], |edges| {
        publish_raw_directed_region(&[
            ContourInput { fragments: &edges[..4], closure: Closed },
            ContourInput { fragments: &edges[4..], closure: Closed },
        ], TOKEN).unwrap()
    });
    let b = publish(rect(0, 2, 19, 4));
    let control = super::control_bytes().unwrap();
    let ledger = ResourceLedger::new(0, control, 1 << 20, 1 << 20).unwrap();
    let mut left = super::source::read(&a, &ledger, TOKEN).unwrap().unwrap();
    let right = super::source::read(&b, &ledger, TOKEN).unwrap().unwrap();
    for (id, extent) in left.as_mut_slice().iter_mut().enumerate() {
        if matches!(a.edge(id).unwrap().geometry, crate::PublishedRegionGeometry::Arc { .. }) {
            extent.bounds[1] = [Q::ZERO; 2];
        }
    }
    let candidate = candidate([left.as_slice(), right.as_slice()], &ledger, TOKEN)
        .unwrap().expect("错误圆盒掩盖真实相交");
    assert_eq!(candidate.walks, 1);
    drop(left);
    drop(right);
    let result = publish_candidate([&a, &b], candidate, &ledger, TOKEN, |_| {});
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
}
