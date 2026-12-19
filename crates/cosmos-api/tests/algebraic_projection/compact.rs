use super::*;
use cosmos_api::{AlgebraicProjection, ConvexInset, DirectedFragment, FillRule};

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);
const Y: Frame<'static> = Frame::from_integers([0,0],[0,1]);
const NONE: CancellationToken<'static> = CancellationToken::empty();

fn same_interval(a: &AlgebraicProjection, b: &AlgebraicProjection) {
    assert_eq!((a.interval_count(),b.interval_count()),(1,1));
    let (u,v) = (a.interval(0).unwrap(),b.interval(0).unwrap());
    assert_eq!(u.start.compare(v.start).unwrap(),Equal);
    assert_eq!(u.end.compare(v.end).unwrap(),Equal);
    assert_eq!(u.is_point,v.is_point);
}

#[test]
fn irrational_segment_matches_the_general_inset_in_both_directions() {
    // 可行中心是 x=1, 1+√2 ≤ y ≤ 4 的闭线段。
    let ring = [[0,0],[2,2],[2,5],[0,5]];
    let polygon = ring.map(|[x,y]| p(x,y));
    let inset = AlgebraicRegion::inset_convex_polygon_ordinary(&polygon,1).unwrap();
    let (vertical,cost) = inset.project_onto_line_with_cost(Y,NONE)
        .expect("内缩仅剩线段时仍须返回完整投影");
    let ConvexInset::Segment(segment) = inset else { panic!("应为闭线段") };
    assert_eq!(cost.projected_edge_count,1);
    assert_eq!(cost.result_allocation_bytes,vertical.allocation_bytes());
    let row = vertical.interval(0).unwrap();
    assert_eq!(row.start.compare_integer(2).unwrap(),Greater);
    assert_eq!(row.start.compare_integer(3).unwrap(),Less);
    assert_eq!(row.end.compare_integer(4).unwrap(),Equal);
    let edges: [_;4] = core::array::from_fn(|i| DirectedFragment::Segment {
        start:ring[i], end:ring[(i+1)%4],
    });
    let region = Region::from_filled_contours(&[&edges],FillRule::NonZero).unwrap();
    let general = AlgebraicRegion::inset_region_ordinary(&region,1).unwrap();
    let reverse = Frame::from_integers([8,1],[0,-2]);
    for f in [X,Y,reverse] {
        let reference = general.project_onto_line(f).unwrap();
        let compact = segment.project_onto_line(f).unwrap();
        same_interval(&compact,&reference);
        same_interval(&compact,&inset.project_onto_line(f).unwrap());
    }
    let (cross,cost) = segment.project_onto_line_with_cost(X,NONE).unwrap();
    assert_eq!(cost.projected_edge_count,1);
    let collapsed = cross.interval(0).unwrap();
    assert!(collapsed.is_point);
    assert_eq!(collapsed.start.compare_integer(1).unwrap(),Equal);
    let lower = segment.endpoints()[0].project_onto_line(Y).unwrap();
    let dot = lower.interval(0).unwrap();
    assert!(dot.is_point);
    assert_eq!(dot.start.compare(row.start).unwrap(),Equal);
}

#[test]
fn isolated_center_and_empty_keep_different_occupancy_and_validate_the_frame() {
    let triangle = [p(0,0),p(4,0),p(0,3)];
    let make = |radius| AlgebraicRegion::inset_convex_polygon_ordinary(&triangle,radius).unwrap();
    let (only,empty) = (make(1),make(2));
    let ConvexInset::Point(point) = only else { panic!("应只剩内心") };
    assert!(matches!(empty,ConvexInset::Empty));
    let axis = Frame::from_integers([-2,0],[1,1]);
    let (image,cost) = only.project_onto_line_with_cost(axis,NONE).unwrap();
    let (single,one) = point.project_onto_line_with_cost(axis,NONE).unwrap();
    assert_eq!((cost.projected_edge_count,one.projected_edge_count),(0,0));
    assert_eq!((cost.borrowed_bytes,one.borrowed_bytes),(0,0));
    drop(only);
    same_interval(&image,&single);
    let row = image.interval(0).unwrap();
    assert!(row.is_point);
    assert_eq!(row.start.compare_integer(2).unwrap(),Equal);
    let (blank,cost) = empty.project_onto_line_with_cost(axis,NONE).unwrap();
    assert!(blank.is_empty());
    assert_eq!(blank.frame().unwrap().origin[0].sign(),-1);
    assert_eq!(cost.projected_edge_count,0);
    assert_eq!(blank.compare_gap_nm(&image,0).unwrap(),None);
    let invalid = Frame::from_integers([0;2],[0;2]);
    let err = empty.project_onto_line(invalid).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for result in [empty.project_onto_line_with_cancel(axis,cancel.token()),
        point.project_onto_line_with_cancel(axis,cancel.token())] {
        let err = result.err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn surviving_area_is_borrowed_once_and_its_projection_outlives_the_enum() {
    let polygon = [p(0,0),p(6,0),p(6,4),p(0,4)];
    let inset = AlgebraicRegion::inset_convex_polygon_ordinary(&polygon,1).unwrap();
    let ConvexInset::Area(ref area) = inset else { panic!("应保留有内部的矩形") };
    let state = CancellationState::new();
    let (direct,base) = area.project_onto_line_with_cost(X,state.token()).unwrap();
    let (whole,cost) = inset.project_onto_line_with_cost(X,state.token()).unwrap();
    assert_eq!(cost.projected_edge_count,4);
    assert_eq!(cost.borrowed_bytes,base.borrowed_bytes);
    assert!(cost.peak_controlled_bytes >= base.peak_controlled_bytes
        + (size_of::<ConvexInset>()-size_of::<AlgebraicRegion>()) as u64);
    drop(inset);
    same_interval(&whole,&direct);
    let row = whole.interval(0).unwrap();
    assert_eq!(row.start.compare_integer(1).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(5).unwrap(),Equal);
}
