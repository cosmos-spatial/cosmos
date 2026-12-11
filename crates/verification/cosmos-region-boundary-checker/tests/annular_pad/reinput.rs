use super::{
    CCW, Equal, TOKEN, compare_points, copy_constructed_point,
    event_merge_support::{arc, each_open, fragments, line, r},
    fragment_pair_capacity, fragment_pair_intersection,
    publication::{publish_checked_region, publish_support},
    q, with_checked,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{FragmentIntersectionStorage, OverlapComponent, PointInput};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary_checker::PublishedRegion;
use cosmos_support_checker::PublishedSupport;

fn published_circles() -> (PublishedSupport, PublishedRegion) {
    fragments([
        arc([2, -3, 2], [3, -2], [1, -2], CCW),
        arc([2, -3, 2], [1, -2], [3, -2], CCW),
    ], |input| {
        let contours = each_open(&input);
        let support = publish_support(&contours);
        let mut region = None;
        with_checked(&contours, &[0, 0], 0, |checked| {
            region = Some(publish_checked_region(checked));
        });
        (support, region.unwrap())
    })
}

#[test]
fn published_arc_pair_keeps_both_branches_and_constructed_point_outlives_owners() {
    let mut output = Vec::new();
    let points = {
        let (support, region) = published_circles();
        let left = support.edge_input(0, TOKEN).unwrap();
        let right = region.edge_input(0, TOKEN).unwrap();
        let mut scratch = vec![0; left.reborrow_workspace_layout(TOKEN).unwrap().capacity()
            .max(right.reborrow_workspace_layout(TOKEN).unwrap().capacity())];
        let left = left.reborrow(&mut scratch, TOKEN).unwrap();
        let right = right.reborrow(&mut scratch, TOKEN).unwrap();
        assert_eq!(left.component_bits(), (2, 2));
        assert_eq!(right.component_bits(), (2, 2));
        let left = left.view(&mut scratch, TOKEN).unwrap();
        let right = right.view(&mut scratch, TOKEN).unwrap();
        drop(scratch);

        let overlap = {
            let (first, second) = (left.fragment(), right.fragment());
            let cap = fragment_pair_capacity(first, second, 2, 2).unwrap();
            let mut scratch = vec![0; cap.workspace_layout().capacity()];
            let mut discarded_output = vec![0; cap.output_layout().capacity()];
            match fragment_pair_intersection(first, second, &mut scratch, &mut discarded_output, &cap, TOKEN)
                .unwrap().into_storage()
            {
                FragmentIntersectionStorage::Overlap(parts) => parts,
                _ => panic!("同圆的相同半弧须借输入返回重叠分量"),
            }
        };
        assert_eq!(overlap.len(), 1);
        let Some(OverlapComponent::Arc(arc)) = overlap.get(0) else { panic!("应为一条非零同圆重叠弧") };
        let [left_end, right_end] = arc.endpoints();
        assert_anchor(left_end, IntegerSign::Negative);
        assert_anchor(right_end, IntegerSign::Positive);
        assert!(matches!(arc.direction(), CCW));

        // 左极点沿逆时针离开后进入下半圆，x=2 只能产生 2,-3−√2。
        fragments([line([1, 0, -2], [2, -6], [2, 0])], |[query]| {
            let cap = fragment_pair_capacity(query, right.fragment(), 2, 3).unwrap();
            output.resize(cap.output_layout().capacity(), 0);
            let mut scratch = vec![0; cap.workspace_layout().capacity()];
            match fragment_pair_intersection(query, right.fragment(), &mut scratch, &mut output, &cap, TOKEN)
                .unwrap().into_storage()
            {
                FragmentIntersectionStorage::Points(points) => points,
                _ => panic!("异载体必须使用独立输出存储"),
            }
        })
    };
    assert_eq!(points.len(), 1);
    assert_eq!(compare_points(copy_constructed_point(points.get(0).unwrap()), [r(2, 1), q((-3, 1), false, (2, 1))]), Equal);
}

fn assert_anchor(point: PointInput<'_, '_, '_>, sign: IntegerSign) {
    assert!(matches!((point.x.sign(), sign),
        (IntegerSign::Negative, IntegerSign::Negative) | (IntegerSign::Positive, IntegerSign::Positive)));
    let center = point.x.center();
    assert_eq!(center.numerator().magnitude().limbs(), [2]);
    assert_eq!(center.denominator().limbs(), [1]);
    let radical = point.x.radicand().unwrap();
    assert_eq!(radical.numerator().magnitude().limbs(), [2]);
    assert_eq!(radical.denominator().limbs(), [1]);
    assert!(point.y.radicand().is_none());
    assert!(matches!(point.y.center().numerator().sign(), IntegerSign::Negative));
    assert_eq!(point.y.center().numerator().magnitude().limbs(), [3]);
    assert_eq!(point.y.center().denominator().limbs(), [1]);
}

#[test]
fn published_edge_reinput_rejects_bad_index_short_workspace_and_cancellation() {
    let (support, region) = published_circles();
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    assert_eq!(support.edge_input(usize::MAX, TOKEN).err().unwrap().code, ErrorCode::ResultIndexOutOfRange);
    assert_eq!(region.edge_input(usize::MAX, TOKEN).err().unwrap().code, ErrorCode::ResultIndexOutOfRange);
    assert_eq!(support.edge_input(usize::MAX, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(region.edge_input(usize::MAX, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
    for edge in [support.edge_input(0, TOKEN).unwrap(), region.edge_input(0, TOKEN).unwrap()] {
        let words = edge.reborrow_workspace_layout(TOKEN).unwrap().capacity();
        let mut scratch = vec![u32::MAX; words];
        let short = &mut scratch[..words - 1];
        assert_eq!(edge.reborrow(short, TOKEN).err().unwrap().code, ErrorCode::InternalInvariantViolation);
        assert_eq!(edge.reborrow(short, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert!(scratch.iter().all(|&word| word == u32::MAX));
        let edge = edge.reborrow(&mut scratch, TOKEN).unwrap();
        scratch.fill(u32::MAX);
        let short = &mut scratch[..words - 1];
        assert_eq!(edge.view(short, TOKEN).err().unwrap().code, ErrorCode::InternalInvariantViolation);
        assert_eq!(edge.view(short, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert!(scratch.iter().all(|&word| word == u32::MAX));
        let view = edge.view(&mut scratch, TOKEN).unwrap();
        let cosmos_intersection::PrimitiveFragment::Arc { endpoints, .. } = view.fragment() else { panic!("应为圆弧") };
        assert_anchor(endpoints[0], IntegerSign::Negative);
    }
}
