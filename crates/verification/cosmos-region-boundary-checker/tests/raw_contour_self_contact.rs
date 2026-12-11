#[path = "../../../geometry/cosmos-intersection/tests/event_merge_support/mod.rs"]
#[allow(dead_code)]
mod event_merge_support;

use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise},
    ContourClosure::{Closed, Open},
    ContourInput, PrimitiveFragment,
};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Interior};
use cosmos_region_boundary_checker::{
    PublishedRegion, PublishedRegionGeometry, RegionRational, publish_raw_directed_region,
};
use cosmos_support_checker::{
    ContourPassage,
    ContourPassageKind::{self, Interior as InteriorPassage, Join, OpenEnd},
    ContourRelationKind, OriginalFragmentPosition, recognize_raw_contour_relation,
};
use event_merge_support::{Spec, arc, fragments, line};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn sides_and_arc() -> [Spec; 5] {
    [
        line([1, 0, -3], [3, 0], [3, 1]),
        line([0, 1, -1], [3, 1], [1, 1]),
        arc([0, 1, 1], [1, 1], [-1, 1], Clockwise),
        line([0, 1, -1], [-1, 1], [-3, 1]),
        line([1, 0, 3], [-3, 1], [-3, 0]),
    ]
}

fn uncut_contour() -> [Spec; 6] {
    let [right, upper_right, arc, upper_left, left] = sides_and_arc();
    [line([0, 1, 0], [-3, 0], [3, 0]), right, upper_right, arc, upper_left, left]
}

fn contact_passages(contours: &[ContourInput<'_, '_, '_>; 1]) -> [ContourPassage; 2] {
    let result = recognize_raw_contour_relation(contours, TOKEN).unwrap();
    let report = result.report().expect("同一轮廓应报告一处接触");
    assert_eq!(report.kind(), ContourRelationKind::Contact);
    report.passages().unwrap()
}

fn position(fragment: OriginalFragmentPosition) -> (u64, u64) {
    (fragment.contour(), fragment.fragment())
}

fn find_passage(passages: [ContourPassage; 2], kind: ContourPassageKind) -> ContourPassage {
    passages.into_iter().find(|passage| passage.kind() == kind).unwrap()
}

fn assert_interior_passages(passages: [ContourPassage; 2], fragments: [u64; 2]) {
    let mut actual = passages.map(|passage| {
        assert_eq!(passage.kind(), InteriorPassage);
        position(passage.fragment().unwrap())
    });
    actual.sort_unstable();
    assert_eq!(actual, fragments.map(|fragment| (0, fragment)));
}

fn is_nonnegative_integer(value: RegionRational<'_>, expected: u32) -> bool {
    if value.denominator_limbs() != [1] {
        return false;
    }
    match value.sign() {
        IntegerSign::Zero => expected == 0 && value.numerator_limbs().is_empty(),
        IntegerSign::Positive => expected != 0 && value.numerator_limbs() == [expected],
        IntegerSign::Negative => false,
    }
}

fn assert_two_material_walks(result: &PublishedRegion) {
    assert_eq!((result.point_count(), result.edge_count()), (7, 8));
    assert_eq!((result.walk_count(), result.component_count()), (2, 3));
    let mut origins = (0..result.point_count()).filter(|&id| {
        result.point(id).unwrap().0.into_iter().all(|coordinate| {
            coordinate.radical().is_none()
                && is_nonnegative_integer(coordinate.center(), 0)
        })
    });
    let tangent = origins.next().expect("相切处应保留精确顶点 (0, 0)");
    assert_eq!(origins.next(), None);

    assert_eq!(result.component(0).unwrap().kind, Exterior);
    let [first, second] = [0, 1].map(|id| result.walk(id).unwrap().left_component);
    assert_ne!(first, second);
    for (walk_id, component_id) in [first, second].into_iter().enumerate() {
        let component = result.component(component_id).unwrap();
        assert_eq!(component.kind, Interior);
        assert!(component.members().eq([walk_id]));
        let walk = result.walk(walk_id).unwrap();
        assert_eq!(walk.edge_count(), 4);
        let mut incident = 0;
        let mut arcs = 0;
        for id in walk.edges() {
            let edge = result.edge(id).unwrap();
            assert_eq!((edge.walk, edge.left_component, edge.right_component),
                (walk_id, component_id, 0));
            let meets_tangent = edge.endpoints.contains(&tangent);
            incident += usize::from(meets_tangent);
            if let PublishedRegionGeometry::Arc { h, k, radius_squared, direction } = edge.geometry {
                assert!(matches!(direction, Clockwise));
                assert!(is_nonnegative_integer(h, 0));
                assert!(is_nonnegative_integer(k, 1));
                assert!(is_nonnegative_integer(radius_squared, 1));
                assert!(meets_tangent);
                arcs += 1;
            }
        }
        assert_eq!((incident, arcs), (2, 1));
    }
}

#[test]
fn closed_contour_touches_itself_at_two_fragment_interiors() {
    // 底边与非相邻下半圆只在 (0, 0) 相切，左右两块材料内部在此点断开。
    let result = fragments(uncut_contour(), |sources| {
        let contours = [ContourInput { fragments: &sources, closure: Closed }];
        assert_interior_passages(contact_passages(&contours), [0, 3]);
        publish_raw_directed_region(&contours, TOKEN).unwrap()
    });
    assert_two_material_walks(&result);
}

#[test]
fn splitting_at_the_self_contact_preserves_contact_and_material() {
    let [right, upper_right, arc, upper_left, left] = sides_and_arc();
    let result = fragments([
        line([0, 1, 0], [-3, 0], [0, 0]),
        line([0, 1, 0], [0, 0], [3, 0]),
        right, upper_right, arc, upper_left, left,
    ], |sources| {
        let contours = [ContourInput { fragments: &sources, closure: Closed }];
        let passages = contact_passages(&contours);
        let join = find_passage(passages, Join);
        let arc = find_passage(passages, InteriorPassage);
        assert_eq!(join.join().unwrap().map(position), [(0, 0), (0, 1)]);
        assert_eq!(position(arc.fragment().unwrap()), (0, 4));
        publish_raw_directed_region(&contours, TOKEN).unwrap()
    });
    assert_two_material_walks(&result);
}

#[test]
fn reversing_a_closed_contour_preserves_self_contact_but_material_is_rejected() {
    fragments(uncut_contour(), |mut sources| {
        sources.reverse();
        let reversed = sources.map(|fragment| match fragment {
            PrimitiveFragment::Segment { line, endpoints: [start, end] } => {
                PrimitiveFragment::Segment { line, endpoints: [end, start] }
            }
            PrimitiveFragment::Arc { circle, endpoints: [start, end], direction } => {
                let direction = match direction {
                    Clockwise => Counterclockwise,
                    Counterclockwise => Clockwise,
                };
                PrimitiveFragment::Arc { circle, endpoints: [end, start], direction }
            }
        });
        let contours = [ContourInput { fragments: &reversed, closure: Closed }];
        assert_interior_passages(contact_passages(&contours), [2, 5]);
        let error = publish_raw_directed_region(&contours, TOKEN).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
    });
}

#[test]
fn open_end_contacts_the_interior_of_its_own_earlier_segment() {
    fragments([
        line([0, 1, 0], [-2, 0], [2, 0]),
        line([1, 0, -2], [2, 0], [2, 2]),
        line([1, -1, 0], [2, 2], [0, 0]),
    ], |sources| {
        let contours = [ContourInput { fragments: &sources, closure: Open }];
        let passages = contact_passages(&contours);
        let old_segment = find_passage(passages, InteriorPassage);
        let end = find_passage(passages, OpenEnd);
        assert_eq!(position(old_segment.fragment().unwrap()), (0, 0));
        assert_eq!(position(end.fragment().unwrap()), (0, 2));
        let error = publish_raw_directed_region(&contours, TOKEN).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
    });
}
