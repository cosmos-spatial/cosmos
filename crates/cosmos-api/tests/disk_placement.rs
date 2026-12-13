use cosmos_api::{
    Disk, DiskPlacement::*, Point, RawPoint32, Region, RegionComponentLocation as Location,
    region_connectivity,
};

fn disk(x:i32,y:i32,diameter_nm:u32) -> Disk {
    Disk { center:Point::try_from_i32(RawPoint32::new(x,y)).unwrap(),diameter_nm }
}

#[test]
fn whole_disks_keep_half_nanometres_and_original_centers() {
    let target = Region::rectangle([0,0],[10,10]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let hits = c.classify_disks(&[
        disk(5,5,9),disk(5,5,10),disk(5,5,11),
        disk(-5,5,9),disk(-5,5,10),disk(-5,5,11),
        disk(0,0,1),disk(0,0,0),disk(5,5,9),
    ]).expect("整盘包覆与圆心定位同时可见");
    let expected = [
        StrictlyInside,CoveredWithContact,Straddles,Disjoint,Touches,Straddles,
        Straddles,Empty,StrictlyInside,
    ];
    assert!(!hits.is_empty());
    assert_eq!(hits.len(),expected.len());
    for (i,kind) in expected.into_iter().enumerate() { assert_eq!(hits.get(i),Some(kind)); }
    assert_eq!(hits.center(2),Some(Location::Interior { interior:0,closed:0 }));
    assert_eq!(hits.center(5),Some(Location::Complement { complement:0 }));
    assert_eq!(hits.center(6),hits.center(7));
    let Some(Location::Boundary { closed:0,pieces }) = hits.center(7) else { panic!("顶点") };
    assert_eq!(pieces.len(),2);
    assert_eq!(hits.center(0),hits.center(8));
    assert_eq!(hits.get(hits.len()),None);
    assert_eq!(hits.center(usize::MAX),None);
    assert!(c.classify_disks(&[]).unwrap().is_empty());
}

use cosmos_api::{
    AlgebraicRegion, ArcDirection::Counterclockwise, CancellationState, DirectedFragment,
    ErrorCode, ErrorStage, RegionConnectivity, relate_regions, union_disks,
};

/// 按每一个实际闭盘独立构造九格关系，不把中心类别当作整盘类别。
fn compare(c:&RegionConnectivity<'_>,queries:&[Disk]) {
    let hits = c.classify_disks(queries).unwrap();
    let points:Vec<_> = queries.iter().map(|q| q.center).collect();
    let centers = c.locate_batch(&points).unwrap();
    for (i,&q) in queries.iter().enumerate() {
        let area = union_disks(&[q]).unwrap();
        let r = relate_regions(c.input(),&area).unwrap();
        let kind = if q.diameter_nm==0 { Empty }
            else if r.contains_in_interior() { StrictlyInside }
            else if r.covers() { CoveredWithContact }
            else if r.touches() { Touches }
            else if !r.intersects() { Disjoint }
            else { Straddles };
        assert_eq!(hits.get(i),Some(kind),"{q:?}");
        assert_eq!(hits.center(i),centers.get(i));
    }
}

#[test]
fn coincident_circle_disk_hole_and_complete_island_have_different_meanings() {
    let inner = disk(0,0,10);
    let circle = union_disks(&[inner]).unwrap();
    let outer = union_disks(&[disk(0,0,40)]).unwrap();
    let outer = AlgebraicRegion::offset_region(&outer,0).unwrap();
    let ring = AlgebraicRegion::difference((&outer,&circle)).unwrap();
    let probes = [
        inner,disk(0,0,9),disk(0,0,11),disk(0,0,41),disk(3,4,1),
        disk(6,8,10),disk(6,8,9),disk(6,8,11),disk(3,4,0),disk(12,16,1),
    ];
    let island = region_connectivity(&circle).unwrap();
    let frame = region_connectivity(&ring).unwrap();
    compare(&island,&probes);
    compare(&frame,&probes);
    let a = island.classify_disks(&probes).unwrap();
    let b = frame.classify_disks(&probes).unwrap();
    assert_eq!(a.get(0),Some(CoveredWithContact));
    assert_eq!(b.get(0),Some(Touches));
    assert_eq!(b.center(0),Some(Location::Complement { complement:1 }));
    assert_eq!(a.get(3),Some(Straddles));
    assert_eq!(b.get(3),Some(Straddles));
    assert_eq!(b.get(5),Some(CoveredWithContact));
    assert_eq!(a.get(5),Some(Touches));
}

#[test]
fn support_line_and_segment_or_arc_endpoint_need_different_minima() {
    let line = |start,end| DirectedFragment::Segment { start,end };
    let triangle = Region::from_directed_boundaries(&[&[
        line([0,0],[40,0]),line([40,0],[0,30]),line([0,30],[0,0]),
    ]]).unwrap();
    let probes = [
        disk(10,10,20),disk(10,10,19),disk(10,10,21),disk(-3,-4,10),
        disk(-3,-4,9),disk(-3,-4,11),disk(26,23,20),disk(26,23,19),disk(26,23,21),
    ];
    compare(&region_connectivity(&triangle).unwrap(),&probes);
    let expanded = AlgebraicRegion::offset_region(&triangle,1).unwrap();
    compare(&region_connectivity(&expanded).unwrap(),&probes);
    let pair = union_disks(&[disk(-3,0,11),disk(3,0,11)]).unwrap();
    compare(&region_connectivity(&pair).unwrap(),&[
        disk(0,0,9),disk(0,0,10),disk(0,6,2),disk(0,6,3),disk(-3,0,11),
    ]);
}

#[test]
fn high_degree_endpoint_threshold_is_not_rounded() {
    const L:i32 = 1_000_000;
    let capsule = |a:[i32;2],b:[i32;2],v:[i32;2]| {
        let shift = |[x,y]:[i32;2],s| [x+s*v[0],y+s*v[1]];
        let [a0,b0,b1,a1] = [shift(a,-1),shift(b,-1),shift(b,1),shift(a,1)];
        [
            DirectedFragment::Segment { start:a0,end:b0 },
            DirectedFragment::Arc { start:b0,end:b1,center:b,direction:Counterclockwise },
            DirectedFragment::Segment { start:b1,end:a1 },
            DirectedFragment::Arc { start:a1,end:a0,center:a,direction:Counterclockwise },
        ]
    };
    let a = capsule([-10*L,10*L],[0,0],[L,L]);
    let b = capsule([4*L,0],[24*L,-10*L],[L,2*L]);
    let source = Region::from_directed_boundaries(&[&a,&b]).unwrap();
    let wide = AlgebraicRegion::offset_region(&source,L as u32).unwrap();
    let mask = Region::rectangle([L,-3*L],[2*L,0]).unwrap();
    let target = AlgebraicRegion::difference((&mask,&wide)).unwrap();
    assert!(target.try_to_region().unwrap().is_none());
    let c = region_connectivity(&target).unwrap();
    // 同 algebraic_metric/higher_degree 的两圆交点。最近距离介于 3009292 和 3009293 nm。
    let probes = [6_018_584,6_018_585,6_018_586].map(|d| disk(2*L,L,d));
    let hits = c.classify_disks(&probes).unwrap();
    assert_eq!((hits.get(0),hits.get(2)),(Some(Disjoint),Some(Straddles)));
    compare(&c,&probes);
}

#[test]
fn extreme_boxes_empty_target_and_cancellation_do_not_change_source_order() {
    let q = disk(-1_000_000_000,1_000_000_000,u32::MAX);
    let empty = union_disks(&[]).unwrap();
    let blank = region_connectivity(&empty).unwrap();
    let row = blank.classify_disks(&[q,disk(2,3,0)]).unwrap();
    assert_eq!((row.get(0),row.get(1)),(Some(Disjoint),Some(Empty)));
    assert_eq!(row.center(0),Some(Location::Complement { complement:0 }));
    let target = union_disks(&[q]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let hits = c.classify_disks(&[q,Disk { diameter_nm:u32::MAX-1,..q }]).unwrap();
    assert_eq!((hits.get(0),hits.get(1)),(Some(CoveredWithContact),Some(StrictlyInside)));
    let state = CancellationState::new();
    state.request_cancel();
    for index in [&blank,&c] {
        let e = index.classify_disks_with_cancel(&[],state.token()).err().unwrap();
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
