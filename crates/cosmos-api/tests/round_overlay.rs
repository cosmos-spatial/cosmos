use cosmos_api::{
    ClearanceSupport, DirectedFragment, RegionIntersectionDimension::Curve, RoundSupport,
    intersect_round_supports_ordinary,
};
use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicPointLocation::Interior, AlgebraicRegion, ArcDirection,
    CancellationState, ErrorCode, ErrorStage, Point, RawPoint32, RegionBooleanOperation as Op,
    RegionIntersectionDimension::Area, boolean_round_supports, boolean_round_supports_with_cancel,
    intersect_round_supports_ordinary_with_cancel, relate_regions, union_round_supports,
};

#[path="general_erosion/values.rs"]
mod values;

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn pad(x: i32, y: i32, diameter_nm: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(p(x,y)), diameter_nm }
}
fn ring() -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Circle { center: p(0,0), through: p(3,4) }, diameter_nm: 4 }
}

fn trace(start: [i32; 2], end: [i32; 2], diameter_nm: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }), diameter_nm }
}

#[test]
fn repeated_strips_across_the_same_half_nanometre_contact() {
    let a = trace([0,0],[10,0],3);
    let b = trace([0,4],[10,4],5);
    let hit = intersect_round_supports_ordinary(&[a,a], &[b,b,b]).expect("重复的两批应恰好共边");
    assert_eq!(hit.dimension(), Curve);
    assert!(hit.area().is_empty() && hit.isolated_points().is_empty());
    assert_eq!(hit.contact_curves().len(), 1);
    let Some(View::Segment(seg)) = hit.contact_curves().piece(0) else { panic!("须保留直边") };
    for ([x,y],want) in seg.endpoints.into_iter().zip([0,10]) {
        values::integer(x,want);
        values::rational(y,3,2);
    }
}

#[test]
fn three_dimensions_and_internal_seams_with_duplicate_sources() {
    let a = trace([0,0],[10,0],3);
    let b = trace([0,4],[10,4],5);
    let x = trace([26,0],[34,0],4);
    let y = trace([30,-4],[30,4],4);
    let left = [a,a,pad(20,0,3),x,y,pad(30,0,4)];
    let right = [b,pad(23,0,3),pad(23,0,3),x,y];
    let hit = intersect_round_supports_ordinary(&left,&right).unwrap();
    assert_eq!(hit.dimension(), Area);
    let (area,curves,points) = hit.into_parts();
    let expected = union_round_supports(&[x,y]).unwrap();
    assert!(relate_regions(&area,&expected).unwrap().same_set());
    drop(area);
    assert_eq!(curves.len(), 1);
    drop(curves);
    assert_eq!(points.len(), 1);
    let [u,v] = points.point(0).unwrap();
    values::rational(u,43,2);
    values::integer(v,0);
}

#[test]
fn closed_ring_and_directed_arc_preserve_the_shared_inner_circle() {
    let core = pad(0,0,6);
    let arc = RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Arc {
            start: [-5,0], end: [5,0], center: [0,0], direction: ArcDirection::Clockwise,
        }),
        diameter_nm: 4,
    };
    for item in [ring(),arc] {
        let hit = intersect_round_supports_ordinary(&[core,core], &[item,item]).unwrap();
        assert_eq!(hit.dimension(), Curve);
        assert!(hit.isolated_points().is_empty());
        let curves = hit.contact_curves();
        for i in 0..curves.len() {
            let Some(View::Arc(piece)) = curves.piece(i) else { panic!("必须沿孔圆周") };
            assert!(matches!(piece.direction, ArcDirection::Counterclockwise));
            values::integer(piece.radius_squared,9);
        }
    }
    let fill = boolean_round_supports(&[ring()], &[core], Op::Union).unwrap();
    assert_eq!(fill.locate(p(0,0)).unwrap(), Interior);
    assert!(relate_regions(&fill,&union_round_supports(&[pad(0,0,14)]).unwrap()).unwrap().same_set());
}

#[test]
fn four_operations_match_separately_published_unions_even_with_a_crossing_on_one_side() {
    let a = trace([-10,0],[10,0],3);
    let b = trace([0,-8],[0,8],6);
    let left = [a,b,a,pad(2,2,0)];
    let right = [pad(22,0,0),ring(),trace([-5,2],[8,2],3)];
    let l = union_round_supports(&left).unwrap();
    let r = union_round_supports(&right).unwrap();
    for (op,want) in [
        (Op::Union, AlgebraicRegion::unite((&l,&r))),
        (Op::Intersection, AlgebraicRegion::intersect((&l,&r))),
        (Op::Difference, AlgebraicRegion::difference((&l,&r))),
        (Op::SymmetricDifference, AlgebraicRegion::symmetric_difference((&l,&r))),
    ] {
        let actual = boolean_round_supports(&left,&right,op).unwrap();
        assert!(relate_regions(&actual,&want.unwrap()).unwrap().same_set());
    }
    let other = boolean_round_supports(&right,&left,Op::Difference).unwrap();
    let want = AlgebraicRegion::difference((&r,&l)).unwrap();
    assert!(relate_regions(&other,&want).unwrap().same_set());
}

#[test]
fn empty_zero_and_aliased_inputs_apply_set_laws() {
    let a = [pad(0,0,5),pad(1,1,0),trace([0,0],[8,8],3)];
    let full = union_round_supports(&a).unwrap();
    let zero = &a[1..2];
    assert!(intersect_round_supports_ordinary(&a,zero).unwrap().is_empty());
    assert!(boolean_round_supports(&[], &[], Op::Union).unwrap().is_empty());
    assert!(boolean_round_supports(&[], &a, Op::Difference).unwrap().is_empty());
    assert!(boolean_round_supports(&a, &a, Op::SymmetricDifference).unwrap().is_empty());
    for (l,r,op) in [(&a[..],zero,Op::Difference), (zero,&a,Op::Union), (&a,&a,Op::Intersection)] {
        let actual = boolean_round_supports(l,r,op).unwrap();
        assert!(relate_regions(&actual,&full).unwrap().same_set());
    }
    let common = intersect_round_supports_ordinary(&a,&a).unwrap();
    assert!(common.contact_curves().is_empty() && common.isolated_points().is_empty());
    assert!(relate_regions(common.area(),&full).unwrap().same_set());
}

#[test]
fn invalid_zero_width_right_side_retains_concatenated_index_and_entry_cancel_precedes_it() {
    let left = [pad(0,0,0),pad(1,0,0)];
    let right = [pad(0,2,2), trace([0,0],[0,0],0), trace([1,1],[1,1],3)];
    for e in [
        intersect_round_supports_ordinary(&left,&right).err().unwrap(),
        boolean_round_supports(&left,&right,Op::Difference).err().unwrap(),
    ] {
        assert_eq!((e.code,e.input_index,e.stage),
            (ErrorCode::ContractMismatch,Some(3),Some(ErrorStage::InputValidation)));
    }
    let c = CancellationState::new();
    c.request_cancel();
    for e in [
        intersect_round_supports_ordinary_with_cancel(&left,&right,c.token()).err().unwrap(),
        boolean_round_supports_with_cancel(&[],&[],Op::Union,c.token()).err().unwrap(),
    ] {
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn clipping_a_thick_circle_keeps_the_exact_quartic_cut() {
    // 半径 4 + 2√2 的盘与 x≥1 的窗口相交。窗口用跨越全盘的圆端直段提供。
    let circle = RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(2,2) }, diameter_nm: 8,
    };
    let clip = trace([5,-8],[5,8],8);
    let result = intersect_round_supports_ordinary(&[circle], &[clip]).unwrap();
    assert!(result.contact_curves().is_empty() && result.isolated_points().is_empty());
    let area = result.area();
    let mut cuts = 0;
    for i in 0..area.boundary_piece_count() {
        if let Some(View::Segment(seg)) = area.boundary_piece_view(i) {
            // 保留材料在左，沿 x=1 自上而下。
            for (j,[x,y]) in seg.endpoints.into_iter().enumerate() {
                values::integer(x,1);
                values::quartic(y,j == 0);
            }
            cuts += 1;
        }
    }
    assert_eq!(cuts,1);
}
