use cosmos_api::{
    ArcDirection, CancellationState, CancellationToken, ContourClosure::{Closed, Open},
    DirectedContour, DirectedFragment as Edge, ErrorCode, ErrorStage, Region, WireLength,
    WireLocationScope::*, WireRunMembership as At, WireSet, WireSourceRun as Run, WireVisitReport,
    region_connectivity, trace_wire_visits, unite,
};

fn line(start: [i32; 2], end: [i32; 2]) -> Edge { Edge::Segment { start, end } }

fn strips() -> WireVisitReport {
    let board = unite(&Region::rectangle([-1,-1], [3,11]).unwrap(),
        &Region::rectangle([7,-1], [11,11]).unwrap()).unwrap();
    let edges = [line([0,0],[10,0]), line([10,0],[10,10]), line([10,10],[0,10]), line([0,10],[0,0])];
    let wire = WireSet::from_directed_contours(&[
        DirectedContour { fragments: &[line([-4,2],[-4,3])], closure: Open },
        DirectedContour { fragments: &edges, closure: Closed },
    ]).unwrap();
    trace_wire_visits(&wire, &board).unwrap()
}

#[test]
fn wrap_and_separate_strip_keep_global_rows_after_inputs_drop() {
    let report = strips();
    let runs = report.runs(1, Material).expect("自持报告应接续第二条轮廓的首尾");
    assert_eq!(runs.len(), 2);
    assert_eq!(runs.get(0), Some(Run::Span {
        first: 7..9, second: Some(1..2), start_included: true, end_included: true,
    }));
    assert_eq!(runs.get(1), Some(Run::Span {
        first: 3..6, second: None, start_included: true, end_included: true,
    }));
    assert_eq!(runs.get(2), None);
    let (a, b, x) = (Some(0), Some(1), None);
    for (i, [start, span, end]) in [
        [a,a,a], [a,x,b], [b,b,b], [b,b,b], [b,b,b], [b,x,a], [a,a,a], [a,a,a],
    ].into_iter().enumerate() {
        assert_eq!(runs.membership(i+1), Some(At { start, span, end }));
    }
    assert_eq!(runs.membership(0), None);
    assert_eq!(runs.membership(9), None);
    assert!(core::ptr::eq(runs.report(), &report));
    assert_eq!(runs.rows(), 1..9);
    let (value, cost) = runs.measure_length_with_cost(0,24,CancellationToken::empty()).unwrap();
    assert_eq!(cost.edge_count, 3);
    expect_nm(value, 16);
}

fn integer(words: &[u32]) -> u128 {
    assert!(words.len() <= 4);
    words.iter().rev().fold(0u128, |n, &w| n << 32 | u128::from(w))
}

fn expect_nm(value: WireLength, nm: u128) {
    let v = value.length().unwrap();
    assert_eq!(v.requested_width_bits, 24);
    assert!((24..=96).contains(&v.fraction_bits));
    let (lo, hi) = (integer(v.lower_numerator), integer(v.upper_numerator));
    let exact = nm << v.fraction_bits;
    assert!(lo <= exact && exact <= hi && hi-lo <= 1u128 << (v.fraction_bits-24));
    if nm == 0 { assert_eq!((lo,hi), (0,0)); }
}

#[test]
fn a_cycle_and_a_trip_missing_one_point_have_the_same_length_but_different_membership() {
    let region = Region::rectangle([0,0], [5,5]).unwrap();
    let edges = [line([0,0],[3,-4]), line([3,-4],[0,-4]), line([0,-4],[0,0])];
    for closure in [Open, Closed] {
        let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure }]).unwrap();
        let report = trace_wire_visits(&wire, &region).unwrap();
        let points = report.runs(0, ClosedComponent(0)).unwrap();
        let closed = matches!(closure, Closed);
        assert_eq!(points.len(), if closed { 1 } else { 2 });
        assert_eq!(points.get(0), Some(Run::Point { at: report.junction_before(0).unwrap() }));
        assert_eq!(points.membership(2).unwrap().end, Some(usize::from(!closed)));
        if !closed {
            assert_eq!(points.get(1), Some(Run::Point { at: report.junction_after(2).unwrap() }));
        }
        let (zero, cost) = points.measure_length_with_cost(0,24,CancellationToken::empty()).unwrap();
        assert_eq!(cost.edge_count, 0);
        expect_nm(zero, 0);
        let outside = report.runs(0, ComplementComponent(0)).unwrap();
        assert_eq!(outside.get(0), Some(Run::Span {
            first: 0..3, second: None, start_included: false, end_included: false,
        }));
        expect_nm(outside.measure_length(0,24).unwrap(), 12);
        let all = report.runs(0, All).unwrap();
        assert_eq!(all.get(0), Some(if closed { Run::Cycle { rows: 0..3 } } else {
            Run::Span { first: 0..3, second: None, start_included: true, end_included: true }
        }));
        expect_nm(all.measure_length(0,24).unwrap(), 12);
    }
}

#[test]
fn seam_point_alone_keeps_end_inclusion_without_an_empty_second_range() {
    let region = Region::rectangle([-1,0], [5,5]).unwrap();
    let edges = [line([0,0],[2,-2]), line([2,-2],[2,2]), line([2,2],[0,0])];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Closed }]).unwrap();
    let report = trace_wire_visits(&wire, &region).unwrap();
    for (scope, included) in [(ClosedComponent(0),true), (InteriorComponent(0),false)] {
        let runs = report.runs(0, scope).unwrap();
        assert_eq!(runs.get(0), Some(Run::Span {
            first: 2..4, second: None, start_included: included, end_included: included,
        }));
        assert_eq!(runs.membership(0).unwrap().start, included.then_some(0));
        assert_eq!(runs.membership(3).unwrap().end, included.then_some(0));
    }
}

#[test]
fn wrapped_analytic_arcs_share_one_width_and_outlive_the_report() {
    let (v, cost) = {
        let report = {
            let region = Region::rectangle([3,-9],[8,9]).unwrap();
            let edges = [
                Edge::Arc { start:[5,0], end:[-5,0], center:[0,0], direction:ArcDirection::Counterclockwise },
                Edge::Arc { start:[-5,0], end:[5,0], center:[0,0], direction:ArcDirection::Counterclockwise },
            ];
            let wire = WireSet::from_directed_contours(&[DirectedContour { fragments:&edges, closure:Closed }]).unwrap();
            trace_wire_visits(&wire, &region).unwrap()
        };
        let runs = report.runs(0, Material).unwrap();
        let Some(Run::Span { first, second: Some(second), .. }) = runs.get(0) else { panic!("应跨缝"); };
        assert_eq!((first,second), (report.len()-1..report.len(),0..1));
        runs.measure_length_with_cost(0,32,CancellationToken::empty()).unwrap()
    };
    let length = v.length().unwrap();
    assert_eq!((cost.edge_count,length.requested_width_bits), (2,32));
    let (lo, hi) = (integer(length.lower_numerator), integer(length.upper_numerator));
    assert!((64..=120).contains(&length.fraction_bits));
    assert!(lo <= hi && hi-lo <= 1u128 << (length.fraction_bits-32));
    // 以 10 acos(3/5) nm 的独立外界核对两段合计，先向外舍入到 64 位小数。
    let step = 1u128 << (length.fraction_bits-64);
    assert!((lo/step)*10_000_000 >= 92_729_521u128 << 64);
    assert!(hi.div_ceil(step)*10_000_000 <= 92_729_522u128 << 64);
}

#[test]
fn retraced_hole_wall_agrees_with_the_borrowed_order_for_every_scope() {
    let region = cosmos_api::difference(&Region::rectangle([0,0],[10,10]).unwrap(),
        &Region::rectangle([2,2],[8,8]).unwrap()).unwrap();
    let edges = [line([2,2],[8,2]), line([8,2],[2,2]), line([2,2],[5,5]), line([5,5],[8,8])];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments:&edges, closure:Open }]).unwrap();
    let report = trace_wire_visits(&wire, &region).unwrap();
    let index = region_connectivity(&region).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    for scope in [All, Interior, Boundary, Complement, Material, InteriorComponent(0),
                  ClosedComponent(0), ComplementComponent(0), ComplementComponent(1)] {
        let owned = report.runs(0, scope).unwrap();
        let borrowed = order.runs(0, scope).unwrap();
        assert_eq!(owned.len(), borrowed.len());
        for row in 0..report.len() { assert_eq!(owned.membership(row), borrowed.membership(row)); }
        for i in 0..owned.len() { assert_eq!(owned.get(i), borrowed.get(i)); }
    }
    let boundary = report.runs(0, Boundary).unwrap();
    assert_eq!(boundary.len(), 2);
    expect_nm(boundary.measure_length(0,24).unwrap(), 12);
    expect_nm(boundary.measure_length(1,24).unwrap(), 0);
}

#[test]
fn empty_selection_bad_indices_and_cancellation_stay_distinct() {
    let report = strips();
    let runs = report.runs(0, Material).unwrap();
    assert!(runs.is_empty());
    assert_eq!(runs.rows(), 0..1);
    assert_eq!(runs.membership(0), Some(At { start: None, span: None, end: None }));
    let bad = ErrorCode::ResultIndexOutOfRange;
    assert_eq!(runs.measure_length(0,24).err().unwrap().code, bad);
    assert_eq!(report.runs(2, All).err().unwrap().code, bad);
    for scope in [ClosedComponent(2), InteriorComponent(2), ComplementComponent(1)] {
        assert_eq!(report.runs(1, scope).err().unwrap().code, bad);
    }
    let stop = CancellationState::new();
    stop.request_cancel();
    for err in [report.runs_with_cancel(2, All, stop.token()).err().unwrap(),
                runs.measure_length_with_cancel(0,24,stop.token()).err().unwrap()] {
        assert_eq!((err.code,err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
    expect_nm(report.runs(1, Material).unwrap().measure_length(1,24).unwrap(), 16);
}
