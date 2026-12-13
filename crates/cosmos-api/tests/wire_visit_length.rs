use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment as Edge, MeasureUnit, Region,
    WireLength, WireLengthScope::*, WireSet, region_connectivity,
};

fn line(a: i32, b: i32, y: i32) -> Edge { Edge::Segment { start: [a,y], end: [b,y] } }

fn number(words: &[u32]) -> u128 {
    assert!(words.len() <= 4);
    words.iter().rev().fold(0, |a, &b| a << 32 | u128::from(b))
}

fn encloses_integer(length: WireLength, nm: u128) {
    let v=length.length().unwrap();
    assert_eq!((v.unit, v.requested_width_bits), (MeasureUnit::Nanometre, 24));
    assert!((24..=96).contains(&v.fraction_bits));
    let n=nm<<v.fraction_bits;
    let (lo,hi)=(number(v.lower_numerator),number(v.upper_numerator));
    assert!(lo<=n && n<=hi);
    assert!(hi-lo<=1u128<<(v.fraction_bits-24));
    if nm==0 { assert_eq!((lo,hi),(0,0)); }
}

#[test]
fn reverse_traversal_adds_distance_but_the_support_only_counts_it_once() {
    let wire=WireSet::from_directed_contours(&[
        DirectedContour {fragments:&[line(0,12,0),line(12,0,0)],closure:Open},
        DirectedContour {fragments:&[line(20,23,0)],closure:Open},
    ]).unwrap();
    let r=Region::rectangle([3,-1],[9,1]).unwrap();
    let c=region_connectivity(&r).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    encloses_integer(order.measure_length(0..order.len(), All, 24).expect("累计反向经过"),27);
    encloses_integer(wire.measure_length(24).unwrap(),15);
    encloses_integer(order.measure_length(order.contour_range(0).unwrap(),All,24).unwrap(),24);
    encloses_integer(order.measure_length(order.source_range(1).unwrap(),Interior,24).unwrap(),6);
    encloses_integer(order.measure_length(1..5,InteriorComponent(0),24).unwrap(),12);
    encloses_integer(order.measure_length(1..5,Complement,24).unwrap(),6);
    encloses_integer(order.measure_length(0..order.len(),Boundary,24).unwrap(),0);
}

use cosmos_api::{
    AlgebraicRegion, ArcDirection, CancellationState, CancellationToken, ClearanceSupport,
    ErrorCode, ErrorStage, Point, RawPoint32, RoundSupport, difference, union_round_supports, unite,
};

fn single(edges: &[Edge]) -> WireSet {
    let rows: Vec<_>=edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&rows).unwrap()
}

fn disk(diameter_nm: u32) -> AlgebraicRegion {
    let p=Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p), diameter_nm }]).unwrap()
}

#[test]
fn walls_holes_and_the_unbounded_exterior_use_open_spans() {
    let board=difference(&Region::rectangle([0,0],[20,20]).unwrap(),&Region::rectangle([6,6],[14,14]).unwrap()).unwrap();
    let wire=single(&[line(-2,22,10),line(0,20,0),line(14,6,14)]);
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    for (scope,expected) in [
        (All,52),(Material,40),(Interior,12),(Boundary,28),(Complement,12),
        (ComplementComponent(0),4),(ComplementComponent(1),8),
        (ClosedComponent(0),40),(InteriorComponent(0),12),
    ] {
        let (value,cost)=order.measure_length_with_cost(0..order.len(),scope,24,CancellationToken::empty()).unwrap();
        encloses_integer(value,expected);
        assert_eq!(cost.edge_count,order.len());
        assert_eq!(cost.full_circle_walk_count,0);
    }
    encloses_integer(order.measure_length(order.source_range(2).unwrap(),ComplementComponent(1),24).unwrap(),0);
}

#[test]
fn point_touch_joins_closed_material_but_does_not_charge_boundary_length() {
    let a=Region::rectangle([-3,-4],[0,0]).unwrap();
    let b=Region::rectangle([0,0],[6,8]).unwrap();
    let material=unite(&a,&b).unwrap();
    let wire=single(&[Edge::Segment {start:[-3,-4],end:[6,8]}]);
    let c=region_connectivity(&material).unwrap();
    assert_eq!((c.interior_count(),c.closed_count()),(2,1));
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let id=|row| match order.get(row).unwrap().location {
        cosmos_api::RegionComponentLocation::Interior {interior,..}=>interior,
        _=>panic!("开部应在材料内"),
    };
    assert_ne!(id(0),id(1));
    for (scope,n) in [(InteriorComponent(id(0)),5),(InteriorComponent(id(1)),10),(ClosedComponent(0),15),(Boundary,0)] {
        encloses_integer(order.measure_length(0..2,scope,24).unwrap(),n);
    }
}

fn enclosed(length: WireLength, floor_billionths: u128) {
    let v=length.length().unwrap();
    assert_eq!((v.unit,v.requested_width_bits),(MeasureUnit::Nanometre,32));
    let (lo,hi)=(number(v.lower_numerator),number(v.upper_numerator));
    assert!((64..=120).contains(&v.fraction_bits));
    assert!(lo<=hi && hi-lo<=1u128<<(v.fraction_bits-32));
    let step=1u128<<(v.fraction_bits-64);
    assert!((lo/step)*1_000_000_000 >= floor_billionths<<64);
    assert!(hi.div_ceil(step)*1_000_000_000 <= (floor_billionths+1)<<64);
}

#[test]
fn opposite_semicircles_on_the_same_hole_each_contribute_positive_pi_r() {
    let result={
        let r=AlgebraicRegion::difference((&disk(20),&disk(10))).unwrap();
        let wire=single(&[
            Edge::Arc { start:[5,0],end:[-5,0],center:[0,0],direction:ArcDirection::Counterclockwise },
            Edge::Arc { start:[-5,0],end:[5,0],center:[0,0],direction:ArcDirection::Clockwise },
        ]);
        let c=region_connectivity(&r).unwrap();
        let trace=c.trace_wire(&wire).unwrap();
        let order=trace.source_order().unwrap();
        for id in 0..2 {
            enclosed(order.measure_length(order.source_range(id).unwrap(),Boundary,32).unwrap(),15_707_963_267);
        }
        encloses_integer(order.measure_length(0..order.len(),Interior,24).unwrap(),0);
        order.measure_length(0..order.len(),ClosedComponent(0),32).unwrap()
    };
    enclosed(result,31_415_926_535);
}

#[test]
fn an_irrational_chord_and_a_single_tangent_point_are_not_rounded_to_a_grid() {
    let r=disk(10);
    let wire=single(&[line(9,-9,2),line(-9,9,5)]);
    let c=region_connectivity(&r).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    // y=2 的弦长为 2√21，y=5 与圆只有一个公共点。
    enclosed(order.measure_length(0..order.len(),Material,32).unwrap(),9_165_151_389);
    enclosed(order.measure_length(0..order.len(),Complement,32).unwrap(),26_834_848_610);
    encloses_integer(order.measure_length(0..order.len(),Boundary,24).unwrap(),0);
    encloses_integer(order.measure_length(order.source_range(1).unwrap(),Material,24).unwrap(),0);
}

#[test]
fn empty_rows_validate_component_ids_and_input_cancellation_wins() {
    let board=union_round_supports(&[]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let wire=single(&[]);
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    encloses_integer(order.measure_length(0..0,ComplementComponent(0),24).unwrap(),0);
    for (range,scope,code) in [
        (0..1,All,ErrorCode::ResultIndexOutOfRange),
        (usize::MAX..0,All,ErrorCode::ContractMismatch),
        (0..0,InteriorComponent(0),ErrorCode::ResultIndexOutOfRange),
        (0..0,ClosedComponent(0),ErrorCode::ResultIndexOutOfRange),
        (0..0,ComplementComponent(1),ErrorCode::ResultIndexOutOfRange),
    ] {
        let err=order.measure_length(range,scope,24).err().unwrap();
        assert_eq!((err.code,err.stage),(code,Some(ErrorStage::InputValidation)));
    }
    let stop=CancellationState::new();
    stop.request_cancel();
    let err=order.measure_length_with_cancel(0..1,ClosedComponent(0),24,stop.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn owned_rows_keep_opposite_arc_lengths_and_an_irrational_chord_without_sources() {
    let disk = disk(10);
    let wire = single(&[
        Edge::Arc { start: [5,0], end: [-5,0], center: [0,0], direction: ArcDirection::Counterclockwise },
        Edge::Arc { start: [-5,0], end: [5,0], center: [0,0], direction: ArcDirection::Clockwise },
        line(9,-9,2),
    ]);
    let report = cosmos_api::trace_wire_visits(&wire, &disk).unwrap();
    drop((disk, wire));
    let rows = 0..report.len();
    enclosed(report.measure_length(rows.clone(), Boundary, 32).unwrap(), 31_415_926_535);
    enclosed(report.measure_length(report.source_range(1).unwrap(), Boundary, 32).unwrap(), 15_707_963_267);
    let (value,cost) = report.measure_length_with_cost(rows.clone(), Interior, 32, CancellationToken::empty()).unwrap();
    assert_eq!(cost.edge_count, rows.len());
    drop(report);
    enclosed(value, 9_165_151_389);
}

#[test]
fn owned_windows_check_components_even_when_empty() {
    let report = cosmos_api::trace_wire_visits(&single(&[]), &disk(10)).unwrap();
    encloses_integer(report.measure_length(0..0, ClosedComponent(0), 24).unwrap(), 0);
    assert_eq!(report.measure_length(1..0, All, 24).err().unwrap().code, ErrorCode::ContractMismatch);
    for (rows, scope) in [(0..1, All), (0..0, ComplementComponent(1)), (0..0, InteriorComponent(1))] {
        let err = report.measure_length(rows, scope, 24).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::ResultIndexOutOfRange, Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = report.measure_length_with_cancel(0..1, ClosedComponent(1), 24, state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
