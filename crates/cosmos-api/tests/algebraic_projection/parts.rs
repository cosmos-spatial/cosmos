use super::*;
use cosmos_api::{AlgebraicProjection, AlgebraicOrdinaryIntersection, unite};

const X: Frame<'static> = Frame::from_integers([0,0], [1,0]);
const Y: Frame<'static> = Frame::from_integers([0,0], [0,1]);
const NONE: CancellationToken<'static> = CancellationToken::empty();

fn expect(image: &AlgebraicProjection, rows: &[(i64,i64)]) {
    assert_eq!(image.interval_count(),rows.len());
    for (i,&(a,b)) in rows.iter().enumerate() {
        let item = image.interval(i).unwrap();
        assert_eq!(item.start.compare_integer(a).unwrap(),Equal);
        assert_eq!(item.end.compare_integer(b).unwrap(),Equal);
        assert_eq!(item.is_point,a==b);
    }
}

fn mixed() -> AlgebraicOrdinaryIntersection {
    let rect = |a,b| Region::rectangle(a,b).unwrap();
    let left = AlgebraicRegion::offset_region(&rect([0,0],[30,4]),0).unwrap();
    // 公共矩形 [0,5]×[2,4]、共边 [10,16]×{4} 及独立点 (30,4)。
    let windows = unite(&rect([0,2],[5,6]), &rect([10,4],[16,8])).unwrap();
    let windows = unite(&windows, &rect([30,4],[32,6])).unwrap();
    AlgebraicRegion::intersect_ordinary((&left,&windows)).unwrap()
}

#[test]
fn the_whole_report_keeps_an_area_an_edge_and_a_point() {
    let report = mixed();
    expect(&report.area().project_onto_line(X).unwrap(),&[(0,5)]);
    let image = report.project_onto_line(X).unwrap();
    drop(report);
    expect(&image,&[(0,5),(10,16),(30,30)]);
}

use cosmos_api::{
    ArcDirection, ContourClosure, DirectedContour, DirectedFragment, WireSet, intersect_region_boundaries,
};

#[test]
fn separately_owned_dimensions_merge_and_overlapping_images_are_counted_once() {
    let report = mixed();
    let (x,cost) = report.project_onto_line_with_cost(X,NONE).unwrap();
    assert_eq!(cost.projected_edge_count,report.area().boundary_piece_count()+report.contact_curves().len());
    // x 方向有两个实际空隙。y 方向共边和点都落在面积投影的同一个端点。
    let y = report.project_onto_line(Y).unwrap();
    let (area,curves,points) = report.into_parts();
    expect(&y,&[(2,4)]);
    expect(&curves.project_onto_line(Y).unwrap(),&[(4,4)]);
    let (dot,point_cost) = points.project_onto_line_with_cost(X,NONE).unwrap();
    assert_eq!(point_cost.projected_edge_count,0);
    let line = curves.project_onto_line(X).unwrap();
    let face = area.project_onto_line(X).unwrap();
    drop((area,curves,points));
    expect(&line,&[(10,16)]);
    expect(&dot,&[(30,30)]);
    let combined = face.unite(&dot).unwrap().unite(&line).unwrap();
    expect(&combined,&[(0,5),(10,16),(30,30)]);
    // 锚点平移且反向，整份与分项并在两个净空及各行端点都保持一致。
    let f = Frame::from_integers([30,0],[-1,0]);
    for image in [x,combined] {
        let reversed = image.reframe(f).unwrap();
        expect(&reversed,&[(0,0),(14,20),(25,30)]);
        assert_eq!(reversed.gap_count(),2);
    }
}

fn section() -> WireSet {
    let line = [DirectedFragment::Segment { start: [-9,1], end: [9,1] }];
    WireSet::from_directed_contours(&[DirectedContour {fragments:&line,closure:ContourClosure::Open}]).unwrap()
}

#[test]
fn quartic_boundary_points_never_fill_the_chord() {
    let disk = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center:p(0,0), through:p(2,2) }, diameter_nm:8,
    }]).unwrap();
    let wire = section();
    let chord = wire.intersect_algebraic_region_ordinary(&disk).unwrap();
    let window = Region::rectangle([-9,1],[9,9]).unwrap();
    let hits = wire.intersect_region_boundary(&disk).unwrap();
    let contacts = intersect_region_boundaries(&disk,&window).unwrap();
    drop((disk,wire,window));
    let (interval,cost) = chord.project_onto_line_with_cost(X,NONE).unwrap();
    assert_eq!(cost.projected_edge_count,1);
    assert_eq!(interval.interval_count(),1);
    let cover = interval.interval(0).unwrap();
    assert!(!cover.is_point);
    assert_eq!(cover.end.compare_integer(6).unwrap(),Greater);
    assert_eq!(cover.end.compare_integer(7).unwrap(),Less);
    for report in [hits,contacts] {
        assert!(report.curves().is_empty());
        assert_eq!(report.isolated_points().len(),2);
        let (image,cost) = report.project_onto_line_with_cost(X,NONE).unwrap();
        assert_eq!(cost.projected_edge_count,0);
        expect(&report.project_onto_line(Y).unwrap(),&[(1,1)]);
        let points = report.isolated_points().project_onto_line(X).unwrap();
        drop(report);
        for pair in [image,points] {
            assert_eq!(pair.interval_count(),2);
            for (i,end) in [cover.start,cover.end].into_iter().enumerate() {
                let row = pair.interval(i).unwrap();
                assert!(row.is_point);
                assert_eq!(row.start.compare(end).unwrap(),Equal);
                assert_eq!(row.end.compare(end).unwrap(),Equal);
            }
            let length = pair.measure_length(32).unwrap();
            let bound = length.length().unwrap();
            assert!(bound.lower_numerator.is_empty() && bound.upper_numerator.is_empty());
        }
    }
}

#[test]
fn collapsed_ring_projects_true_arc_extrema_and_a_square_collapses_to_a_point() {
    let ring = |r:i32,direction| {
        let a = [-r,0];
        let b = [r,0];
        [(a,b),(b,a)].map(|(start,end)| DirectedFragment::Arc { start,end,center:[0,0],direction })
    };
    let shell = ring(6,ArcDirection::Counterclockwise);
    let hole = ring(2,ArcDirection::Clockwise);
    let ring = Region::from_directed_boundaries(&[&shell,&hole]).unwrap();
    let result = AlgebraicRegion::inset_region_ordinary(&ring,2).unwrap();
    assert!(result.area.is_empty() && result.points.is_empty());
    // 整圆沿左右锚切成两片，竖向极值均在弧内。
    let (whole,cost) = result.project_onto_line_with_cost(Y,NONE).unwrap();
    assert_eq!(cost.projected_edge_count,2);
    let curves = result.curves.project_onto_line(Y).unwrap();
    drop(result);
    expect(&whole,&[(-4,4)]);
    expect(&curves,&[(-4,4)]);
    let square = Region::rectangle([3,0],[7,4]).unwrap();
    let one = AlgebraicRegion::inset_region_ordinary(&square,2).unwrap();
    let (image,cost) = one.project_onto_line_with_cost(X,NONE).unwrap();
    assert_eq!(cost.projected_edge_count,0);
    expect(&image,&[(5,5)]);
}

#[test]
fn empty_and_cancelled_projections_keep_their_input_contract() {
    let rect = Region::rectangle([0,0],[2,2]).unwrap();
    let empty = AlgebraicRegion::inset_region_ordinary(&rect,2).unwrap();
    let bad = Frame::from_integers([5,2],[0,0]);
    for result in [empty.project_onto_line(bad), empty.curves.project_onto_line(bad), empty.points.project_onto_line(bad)] {
        assert_eq!(result.err().unwrap().code,ErrorCode::ContractMismatch);
    }
    let state = CancellationState::new();
    state.request_cancel();
    let error = empty.project_onto_line_with_cancel(Y,state.token()).err().unwrap();
    assert_eq!((error.code,error.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    let result = empty.project_onto_line(Y).unwrap();
    drop(empty);
    assert!(result.is_empty());
    assert_eq!(result.frame().unwrap().direction[1].numerator_limbs(),&[1]);
}
