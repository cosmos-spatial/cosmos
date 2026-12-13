use cosmos_api::{
    Disk, DiskPlacement::*, Point, RawPoint32, Region, region_connectivity,
};

fn disk(x:i32,y:i32,diameter_nm:u32) -> Disk {
    Disk { center:Point::try_from_i32(RawPoint32::new(x,y)).unwrap(),diameter_nm }
}

use cosmos_api::{
    AlgebraicRegion, CancellationState, ErrorCode, ErrorStage, RegionComponentLocation as Loc,
    RegionConnectivity, union_disks,
};

fn same_placements(c:&RegionConnectivity<'_>,disks:&[Disk]) {
    let expected = c.classify_disks(disks).unwrap();
    let trace = c.trace_disks(disks).unwrap();
    let rows = trace.placements();
    assert_eq!(rows.len(),expected.len());
    for i in 0..expected.len() {
        assert_eq!(rows.get(i),expected.get(i));
        assert_eq!(rows.center(i),expected.center(i));
        let count = trace.hit_count(i).unwrap();
        let hits = (0..count).map(|k| trace.hit(i,k).unwrap()).collect::<Vec<_>>();
        assert!(hits.windows(2).all(|h| h[0].piece<h[1].piece));
        assert_eq!(hits.iter().any(|h| h.enters_interior),rows.get(i)==Some(Straddles));
        assert_eq!(hits.is_empty(),matches!(rows.get(i),Some(Empty|Disjoint|StrictlyInside)));
    }
}

#[test]
fn whole_coincident_hole_appears_once_per_original_not_per_quadrant() {
    let shape = disk(0,0,10);
    let inner = union_disks(&[shape]).unwrap();
    let outer = Region::rectangle([-16,-16],[16,16]).unwrap();
    let wide = AlgebraicRegion::offset_region(&outer,1).unwrap();
    let ring = AlgebraicRegion::difference((&wide,&inner)).unwrap();
    let island = region_connectivity(&inner).unwrap();
    let frame = region_connectivity(&ring).unwrap();
    let qs = [
        shape,disk(0,0,9),disk(0,0,11),disk(0,5,1),disk(3,1,10),
        disk(0,5,0),disk(5,0,1),disk(6,8,10),disk(0,0,60),
    ];
    for c in [&island,&frame] {
        same_placements(c,&qs);
        let out = c.trace_disks(&qs).unwrap();
        assert_eq!(out.hit_count(0),Some(2));
        assert_eq!(out.hit_count(2),Some(2));
        assert_eq!(out.hit_count(3),Some(1));
        assert_eq!(out.hit_count(6),Some(2));
        assert_eq!(out.hit_count(8),Some(c.piece_count()));
        // 北极切口只占一个原号。盘心 (3,1) 到北极恰为 5，
        // 同一原弧的一侧只接触，另一侧严格进入。合并后必须标成进入。
        let north = out.hit(3,0).unwrap().piece;
        let mut found = 0;
        for k in 0..out.hit_count(4).unwrap() {
            let edge = out.hit(4,k).unwrap();
            if edge.piece==north { found+=1; assert!(edge.enters_interior); }
        }
        assert_eq!(found,1);
        let Some(Loc::Boundary { pieces,.. }) = out.placements().center(5) else { panic!("孔顶") };
        assert_eq!(pieces,&[north as u32]);
    }
    let trace = frame.trace_disks(&[shape]).unwrap();
    assert_eq!(trace.placements().get(0),Some(Touches));
    for i in 0..2 {
        let hit = trace.hit(0,i).unwrap();
        assert!(!hit.enters_interior);
        assert_eq!(hit.components.complement,1);
    }
    assert_eq!(island.trace_disks(&[shape]).unwrap().placements().get(0),Some(CoveredWithContact));
}

#[test]
fn tangent_islands_keep_distinct_components_at_a_common_vertex() {
    let target = union_disks(&[disk(-5,0,10),disk(5,0,10)]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let trace = {
        let queries = vec![disk(0,0,1),disk(0,0,0),disk(0,50,8)];
        c.trace_disks(&queries).unwrap()
    };
    assert_eq!(trace.hit_count(0),Some(4));
    let mut seen = [0;2];
    for i in 0..4 {
        let h = trace.hit(0,i).unwrap();
        assert_eq!(h.components.closed,0);
        assert!(h.enters_interior);
        seen[h.components.interior]+=1;
    }
    assert_eq!(seen,[2,2]);
    assert_eq!(trace.hit_count(1),Some(0));
    assert_eq!(trace.hit_count(2),Some(0));
}

#[test]
fn empty_rows_and_cancellation_are_distinct_from_out_of_range() {
    let target = union_disks(&[]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let trace = c.trace_disks(&[disk(0,0,0),disk(0,1,1)]).unwrap();
    assert_eq!(trace.placements().get(0),Some(Empty));
    assert_eq!(trace.placements().get(1),Some(Disjoint));
    assert_eq!(trace.hit_count(0),Some(0));
    assert_eq!(trace.hit_count(1),Some(0));
    assert_eq!(trace.hit_count(2),None);
    assert_eq!(c.trace_disks(&[]).unwrap().hit_count(0),None);
    let state = CancellationState::new();
    state.request_cancel();
    let e = c.trace_disks_with_cancel(&[],state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn crossing_one_wall_must_not_hide_contacts_with_two_other_walls() {
    let square = Region::rectangle([0,0],[10,10]).unwrap();
    let c = region_connectivity(&square).unwrap();
    let trace = c.trace_disks(&[
        disk(3,5,10),disk(-3,-4,10),disk(5,5,16),disk(3,5,10),disk(0,0,0),
    ]).expect("同一盘相遇的全部原边");
    let rows = trace.placements();
    assert_eq!(rows.get(0),Some(Straddles));
    assert_eq!(rows.get(1),Some(Touches));
    assert_eq!(rows.get(2),Some(Straddles));
    assert_eq!(rows.get(4),Some(Empty));
    assert_eq!(rows.len(),5);
    for (q,(count,enter)) in [(3,1),(2,0),(4,4),(3,1),(0,0)].into_iter().enumerate() {
        assert_eq!(trace.hit_count(q),Some(count));
        let mut entered = 0;
        let mut last = None;
        for k in 0..count {
            let row = trace.hit(q,k).unwrap();
            assert!(last.is_none_or(|id| id<row.piece));
            assert_eq!(Some(row.components),c.piece(row.piece));
            entered += usize::from(row.enters_interior);
            last = Some(row.piece);
            if q==0 { assert_eq!(trace.hit(3,k),Some(row)); }
        }
        assert_eq!(entered,enter);
        assert_eq!(trace.hit(q,count),None);
    }
    assert_eq!(trace.hit_count(5),None);
    assert_eq!(trace.hit(usize::MAX,0),None);
    assert_eq!(trace.hit(0,usize::MAX),None);
}
