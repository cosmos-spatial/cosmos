use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicScalarPart::Weight, ArcDirection, CancellationState,
    ClearanceSupport, DirectedFragment, ErrorCode, ErrorStage, Point, RawPoint32, RoundSupport,
    relate_regions, trace_round_union, trace_round_union_with_cancel, union_round_supports, with_exact_export,
};

#[path="general_erosion/values.rs"]
mod values;

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn pad(x: i32, y: i32, d: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(p(x,y)), diameter_nm: d }
}

fn line(x: i32, y: i32, u: i32, d: u32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [x,y], end: [u,y] }),
        diameter_nm: d,
    }
}

#[test]
fn one_canonical_piece_tracks_partial_coincidence_in_both_directions() {
    let result = trace_round_union(&[line(0,0,10,4),line(4,0,14,4)]).expect("保留同宽走线的分段来源");
    let mut top_and_bottom = [false; 2];
    for piece in 0..result.boundary_piece_count() {
        let Some(View::Segment(_)) = result.boundary_piece_view(piece) else { continue };
        assert_eq!(result.span_count(piece), Some(3));
        let order: Vec<_> = (0..3).map(|j| result.span(piece,j).unwrap().sources).collect();
        assert_eq!(order[1], &[0,1]);
        let upper = usize::from(order[0] == [1]);
        assert_eq!(order[0], &[upper as u32]);
        assert_eq!(order[2], &[1 - upper as u32]);
        let xs = [[0,4,10,14],[14,10,4,0]][upper];
        for j in 0..3 {
            let View::Segment(s) = result.span(piece,j).unwrap().geometry else { panic!("应为直边") };
            for ([x,y],want) in s.endpoints.into_iter().zip([xs[j],xs[j+1]]) {
                values::integer(x,want);
                values::integer(y,[-2,2][upper]);
            }
        }
        assert!(result.span(piece,3).is_none());
        top_and_bottom[upper] = true;
    }
    assert_eq!(top_and_bottom,[true,true]);
}

#[test]
fn reversed_duplicates_retain_original_indices_but_touches_and_hidden_pads_do_not() {
    let result = {
        let input = [line(0,0,10,4),pad(4,0,0),line(10,0,0,4), pad(4,0,2),pad(7,4,4)];
        trace_round_union(&input).unwrap()
    };
    assert_eq!(result.boundary_walk_count(),2);
    let (mut cap, mut external, mut side) = (false,false,false);
    for i in 0..result.boundary_piece_count() {
        assert!(result.boundary_piece_topology(i).is_some());
        for j in 0..result.span_count(i).unwrap() {
            let span = result.span(i,j).unwrap();
            match span.geometry {
                View::Segment(_) => {
                    assert_eq!(span.sources, &[0,2]);
                    side = true;
                }
                View::Arc(arc) => {
                    if span.sources == [4] {
                        values::integer(arc.center[1],4);
                        external = true;
                    } else {
                        assert_eq!(span.sources, &[0,2]);
                        values::integer(arc.center[1],0);
                        cap = true;
                    }
                }
                _ => panic!("须有解析载体"),
            }
        }
    }
    assert!(cap && external && side);
    assert!(result.span_count(result.boundary_piece_count()).is_none());
    assert!(result.span(usize::MAX,0).is_none() && result.span(0,usize::MAX).is_none());
    let area = result.into_region();
    let expected = union_round_supports(&[line(0,0,10,4), pad(7,4,4)]).unwrap();
    assert!(relate_regions(&area,&expected).unwrap().same_set());
    let common = cosmos_api::AlgebraicRegion::intersect((&area,&expected)).unwrap();
    drop((area,expected));
    assert!(!common.is_empty());
    let after = union_round_supports(&[line(0,0,10,4), pad(7,4,4)]).unwrap();
    assert!(relate_regions(&common,&after).unwrap().same_set());
}

#[test]
fn irrational_ring_lists_each_occurrence_once_on_both_orientations() {
    let circle = RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(3,3) }, diameter_nm: 2,
    };
    let found = with_exact_export(|| trace_round_union(&[circle, circle]), |result| {
        assert_eq!(result.boundary_walk_count(),2);
        let mut directions = [false; 2];
        for i in 0..result.boundary_piece_count() {
            for j in 0..result.span_count(i).unwrap() {
                let part = result.span(i,j).unwrap();
                assert_eq!(part.sources, &[0,1]);
                let View::Arc(a) = part.geometry else { panic!("须为圆弧") };
                assert!(a.radius_squared.source_root_count() > 0);
                directions[usize::from(matches!(a.direction, ArcDirection::Clockwise))] = true;
            }
        }
        Ok(directions)
    }).unwrap();
    assert_eq!(found, [true,true]);
}

#[test]
fn source_change_at_a_quartic_event_keeps_both_exact_endpoints() {
    let circle = RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(2,2) }, diameter_nm: 8,
    };
    let stripe = RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start:[5,-8], end:[5,8] }),
        diameter_nm: 8,
    };
    let result = trace_round_union(&[circle,stripe]).unwrap();
    let mut found = [false;2];
    for i in 0..result.boundary_piece_count() {
        for j in 0..result.span_count(i).unwrap() {
            let span = result.span(i,j).unwrap();
            let View::Segment(s) = span.geometry else { continue };
            assert_eq!(span.sources, &[1]);
            for (k,[x,y]) in s.endpoints.into_iter().enumerate() {
                if y.coefficient(Weight,0).unwrap().sign() != 0 {
                    values::integer(x,1);
                    values::quartic(y,k == 1);
                    found[k] = true;
                }
            }
        }
    }
    assert_eq!(found,[true,true]);
}

#[test]
fn empty_invalid_and_cancelled_inputs_do_not_publish_false_indices() {
    for input in [&[][..], &[pad(0,0,0)]] {
        let empty = trace_round_union(input).unwrap();
        assert!(empty.is_empty() && empty.span_count(0).is_none() && empty.span(0,0).is_none());
        assert!(empty.into_region().is_empty());
    }
    let e = trace_round_union(&[pad(1,1,2),line(0,0,0,0)]).err().unwrap();
    assert_eq!((e.code,e.input_index), (ErrorCode::ContractMismatch,Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    let e = trace_round_union_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((e.code,e.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
