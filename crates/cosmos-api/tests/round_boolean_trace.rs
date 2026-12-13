use cosmos_api::{
    AlgebraicBoundaryPieceView as View, ArcDirection, ClearanceSupport, Point, RawPoint32,
    AlgebraicRegion, CancellationState, DirectedFragment, ErrorCode, ErrorStage,
    RegionBooleanOperation as Op, RoundSupport, boolean_round_supports, relate_regions,
    trace_round_boolean, trace_round_boolean_with_cancel, union_round_supports, with_exact_export,
};

fn pad(x: i32, y: i32, diameter_nm: u32) -> RoundSupport {
    let p = Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    RoundSupport { support: ClearanceSupport::Point(p),diameter_nm }
}

#[test]
fn a_subtracted_hole_faces_the_other_way() {
    let t = trace_round_boolean(&[pad(0,0,20)], &[pad(0,0,0),pad(0,0,6)], Op::Difference)
        .expect("区分材料外边和扣除的内孔");
    assert_eq!(t.boundary_walk_count(),2);
    let mut found = [false;2];
    for i in 0..t.boundary_piece_count() {
        for j in 0..t.span_count(i).unwrap() {
            let part = t.span(i,j).unwrap();
            let View::Arc(arc) = part.geometry else { panic!("圆孔和外圆都保留解析弧") };
            if matches!(arc.direction,ArcDirection::Clockwise) {
                assert!(part.left.is_none());
                let side = part.right.unwrap();
                assert_eq!(side.sources,&[1]);
                assert!(side.reversed);
                found[1] = true;
            } else {
                assert!(part.right.is_none());
                let side = part.left.unwrap();
                assert_eq!(side.sources,&[0]);
                assert!(!side.reversed);
                found[0] = true;
            }
        }
    }
    assert_eq!(found,[true,true]);
}

fn wire(x: i32, y: i32, u: i32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [x,y], end: [u,y] }),
        diameter_nm: 4,
    }
}

#[test]
fn equal_and_opposite_boundaries_have_distinct_directions() {
    let a = [wire(0,0,10),wire(10,0,0)];
    let same = [pad(0,0,0),a[1]];
    for op in [Op::Union,Op::Intersection] {
        let t = trace_round_boolean(&a,&same,op).unwrap();
        assert!(!t.is_empty());
        for i in 0..t.boundary_piece_count() {
            for j in 0..t.span_count(i).unwrap() {
                let span = t.span(i,j).unwrap();
                let (l,r) = (span.left.unwrap(),span.right.unwrap());
                assert_eq!((l.sources,r.sources),(&[0,1][..],&[1][..]));
                assert!(!l.reversed && !r.reversed);
            }
        }
    }
    for op in [Op::Difference,Op::SymmetricDifference] {
        let t = trace_round_boolean(&a,&a,op).unwrap();
        assert!(t.is_empty() && t.span_count(0).is_none() && t.into_region().is_empty());
    }
    let b = [wire(10,4,0)];
    let traced = trace_round_boolean(&a,&b,Op::Difference).unwrap();
    let mut both = 0;
    for i in 0..traced.boundary_piece_count() {
        for j in 0..traced.span_count(i).unwrap() {
            let span = traced.span(i,j).unwrap();
            let l = span.left.unwrap();
            assert_eq!(l.sources,&[0,1]);
            assert!(!l.reversed);
            if let Some(r) = span.right {
                assert!(r.reversed && matches!(span.geometry,View::Segment(_)));
                assert_eq!(r.sources,&[0]);
                both += 1;
            }
        }
    }
    assert_eq!(both,1);
    assert!(trace_round_boolean(&a,&b,Op::Intersection).unwrap().is_empty());
}

#[test]
fn an_internal_seam_cannot_become_a_source_on_another_materials_edge() {
    // 左批两条直段在 y=2 接合，右批上边缘恰好落在该接缝内部。
    let a = [wire(-4,0,14),wire(-4,4,14)];
    let b = [wire(0,0,10)];
    let t = trace_round_boolean(&a,&b,Op::Intersection).unwrap();
    let mut only_right = 0;
    let mut both = 0;
    for i in 0..t.boundary_piece_count() {
        if !matches!(t.boundary_piece_view(i),Some(View::Segment(_))) { continue; }
        for j in 0..t.span_count(i).unwrap() {
            let span = t.span(i,j).unwrap();
            let r = span.right.unwrap();
            assert!(!r.reversed);
            if let Some(l) = span.left {
                assert!(!l.reversed);
                assert_eq!(l.sources,&[0]);
                both += 1;
            } else { only_right += 1; }
        }
    }
    assert_eq!((only_right,both),(1,1));
    let region = t.into_region();
    let reference = union_round_supports(&b).unwrap();
    let common = AlgebraicRegion::intersect((&region,&reference)).unwrap();
    drop((region,reference));
    assert!(relate_regions(&common,&union_round_supports(&b).unwrap()).unwrap().same_set());
}

#[test]
fn crossing_circles_reverse_alternate_arcs_of_symmetric_difference() {
    let a = [pad(-2,0,10)];
    let b = [pad(2,0,10)];
    for op in [Op::Union, Op::Intersection, Op::Difference, Op::SymmetricDifference] {
        let traced = trace_round_boolean(&a,&b,op).unwrap();
        let mut hits = [[false;2];2];
        for i in 0..traced.boundary_piece_count() {
            let (walk,next) = traced.boundary_piece_topology(i).unwrap();
            assert_eq!(traced.boundary_piece_topology(next).unwrap().0,walk);
            for j in 0..traced.span_count(i).unwrap() {
                let span = traced.span(i,j).unwrap();
                let View::Arc(arc) = span.geometry else { panic!("解析弧") };
                assert_ne!(span.left.is_some(),span.right.is_some());
                let rev = matches!(arc.direction,ArcDirection::Clockwise);
                let side = usize::from(span.right.is_some());
                let src = span.left.or(span.right).unwrap();
                assert_eq!(src.reversed,rev);
                hits[side][usize::from(rev)] = true;
            }
        }
        let expected = match op {
            Op::Union | Op::Intersection => [[true,false];2],
            Op::Difference => [[true,false],[false,true]],
            Op::SymmetricDifference => [[true,true];2],
        };
        assert_eq!(hits,expected);
        let actual = traced.into_region();
        assert!(relate_regions(&actual,&boolean_round_supports(&a,&b,op).unwrap()).unwrap().same_set());
    }
}

#[test]
fn one_sided_overlap_changes_labels_only_where_the_sources_change() {
    let t = trace_round_boolean(&[], &[wire(0,0,10),pad(1,1,0),wire(14,0,4)], Op::Union).unwrap();
    assert!(t.span_count(usize::MAX).is_none() && t.span(0,usize::MAX).is_none());
    let mut found = 0;
    for i in 0..t.boundary_piece_count() {
        if let Some(View::Segment(_)) = t.boundary_piece_view(i) {
            assert_eq!(t.span_count(i),Some(3));
            let s = t.span(i,1).unwrap();
            assert!(s.left.is_none());
            let r = s.right.unwrap();
            assert_eq!(r.sources,&[0,2]);
            assert!(!r.reversed);
            found += 1;
        }
    }
    assert_eq!(found,2);
    let count = with_exact_export(|| trace_round_boolean(&[pad(0,0,4)],&[],Op::Difference), |r| {
        Ok(r.boundary_walk_count())
    }).unwrap();
    assert_eq!(count,1);
}

#[test]
fn cancelled_empty_and_invalid_right_still_report_their_true_reason() {
    let mut bad = wire(0,4,0);
    bad.diameter_nm = 0;
    let e = trace_round_boolean(&[pad(0,0,0)], &[bad], Op::Difference).err().unwrap();
    assert_eq!((e.code,e.input_index),(ErrorCode::ContractMismatch,Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    let e = trace_round_boolean_with_cancel(&[],&[],Op::Union,state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn subtracting_an_irrational_ring_reverses_both_its_boundaries() {
    let point = |x,y| Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    let ring = RoundSupport {
        support: ClearanceSupport::Circle { center: point(0,0), through: point(3,3) }, diameter_nm: 2,
    };
    let t = trace_round_boolean(&[pad(0,0,20)],&[ring],Op::Difference).unwrap();
    assert_eq!(t.boundary_walk_count(),3);
    let mut found = [false;3];
    for i in 0..t.boundary_piece_count() {
        for j in 0..t.span_count(i).unwrap() {
            let s = t.span(i,j).unwrap();
            let View::Arc(arc) = s.geometry else { panic!("保留解析圆环") };
            let cw = matches!(arc.direction,ArcDirection::Clockwise);
            if let Some(r) = s.right {
                assert!(r.reversed && s.left.is_none());
                assert_eq!(r.sources,&[0]);
                found[usize::from(cw)] = true;
            } else {
                assert!(!s.left.unwrap().reversed && !cw);
                found[2] = true;
            }
        }
    }
    assert_eq!(found,[true;3]);
}

#[test]
fn positive_coverage_on_both_sides_removes_even_a_two_to_one_seam() {
    let a = [pad(0,0,20),pad(0,0,6)];
    let t = trace_round_boolean(&a,&a[1..],Op::Intersection).unwrap();
    assert!(!t.is_empty());
    for i in 0..t.boundary_piece_count() {
        for j in 0..t.span_count(i).unwrap() {
            let s = t.span(i,j).unwrap();
            assert!(s.left.is_none());
            let r = s.right.unwrap();
            assert_eq!(r.sources,&[0]);
            assert!(!r.reversed);
        }
    }
}
