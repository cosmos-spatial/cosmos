use cosmos_api::{
    Point, RawPoint32, Region, RegionComponentLocation as Location, RegionSelection,
    difference, region_connectivity, unite,
};

fn p(x:i32,y:i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

#[test]
fn island_hole_outside_and_point_contact_are_individually_addressable() {
    let square = |a,b| Region::rectangle([a,a],[b,b]).unwrap();
    let frame = difference(&square(0,40),&square(4,36)).unwrap();
    let islands = unite(&square(10,16),&square(16,22)).unwrap();
    let board = unite(&frame,&islands).unwrap();
    let index = region_connectivity(&board).unwrap();
    let hits = index.locate_batch(&[
        p(3,3),p(5,5),p(11,11),p(16,16),p(20,20),p(50,50),p(16,16),
    ]).expect("按真实开面和边界定位");
    assert_eq!(hits.len(),7);
    assert_eq!(hits.get(1),Some(Location::Complement { complement:1 }));
    assert_eq!(hits.get(5),Some(Location::Complement { complement:0 }));
    let Some(Location::Interior { interior:i,closed:a }) = hits.get(2) else { panic!("第一座岛") };
    let Some(Location::Interior { interior:j,closed:b }) = hits.get(4) else { panic!("第二座岛") };
    assert_ne!(i,j);
    assert_eq!(a,b);
    let Some(Location::Boundary { closed,pieces }) = hits.get(3) else { panic!("接触点") };
    assert_eq!(closed,a);
    assert_eq!(pieces.len(),4);
    assert!(pieces.windows(2).all(|w| w[0]<w[1]));
    for &piece in pieces {
        let row = index.piece(piece as usize).unwrap();
        assert!(row.interior==i || row.interior==j);
        assert_eq!((row.closed,row.complement),(a,1));
    }
    assert_eq!(hits.get(3),hits.get(6));
    assert!(hits.get(7).is_none() && hits.get(usize::MAX).is_none());
    let part = index.select(RegionSelection::Closed(&[closed])).unwrap();
    assert!(cosmos_api::relate_regions(&part,&islands).unwrap().same_set());
}

use cosmos_api::{
    AlgebraicRegion, CancellationState, ClearanceSupport, ErrorCode, ErrorStage,
    RegionBooleanOperation as Op, RegionPointLocation as Side, RoundSupport, boolean_round_supports,
    union_round_supports,
};

fn pad(x:i32,y:i32,d:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Point(p(x,y)),diameter_nm:d }
}

fn category(value:Location<'_>) -> Side {
    match value {
        Location::Interior { .. } => Side::Interior,
        Location::Boundary { .. } => Side::Boundary,
        Location::Complement { .. } => Side::Exterior,
    }
}

#[test]
fn tangent_hole_walls_report_both_holes_and_all_incident_arcs() {
    let area = boolean_round_supports(&[pad(0,0,30)],&[pad(-3,0,6),pad(3,0,6)],Op::Difference).unwrap();
    let c = region_connectivity(&area).unwrap();
    let points = [p(-3,0),p(3,0),p(0,0),p(15,0),p(0,15),p(-3,3),p(0,-15),p(-15,0)];
    let hits = c.locate_batch(&points).unwrap();
    let mut present = [false;3];
    for i in 0..2 {
        let Some(Location::Complement { complement:h }) = hits.get(i) else { panic!("孔内") };
        present[h] = true;
        let hole = c.select(RegionSelection::Holes(&[h])).unwrap();
        assert_eq!(hole.locate(points[i]).unwrap(),Side::Interior);
        assert_eq!(hole.locate(points[1-i]).unwrap(),Side::Exterior);
    }
    assert_eq!(present,[false,true,true]);
    let Some(Location::Boundary { closed:0,pieces }) = hits.get(2) else { panic!("两孔相切") };
    assert_eq!(pieces.len(),4);
    let mut walls = [0;3];
    for &id in pieces { walls[c.piece(id as usize).unwrap().complement]+=1; }
    assert_eq!(walls,[0,2,2]);
    // 半圆正中间的轴向极点被辅助切成两片，查询只给一个规范原号。
    for (i,n) in [(3,2),(4,1),(5,1),(6,1),(7,2)] {
        let Some(Location::Boundary { pieces,.. }) = hits.get(i) else { panic!("极点") };
        assert_eq!(pieces.len(),n);
    }
}

fn compare_grid(area:&AlgebraicRegion) {
    let c = region_connectivity(area).unwrap();
    let mut points = std::vec::Vec::new();
    for x in -8..=8 {
        for y in -7..=7 { points.push(p(x,y)); }
    }
    let forward = c.locate_batch(&points).unwrap();
    points.reverse();
    let reverse = c.locate_batch(&points).unwrap();
    for (i,&point) in points.iter().enumerate() {
        let item = reverse.get(i).unwrap();
        assert_eq!(Some(item),forward.get(points.len()-1-i));
        assert_eq!(category(item),area.locate(point).unwrap());
    }
}

#[test]
fn irrational_arcs_and_compact_convex_geometry_match_direct_location() {
    let ring = RoundSupport {
        support:ClearanceSupport::Circle { center:p(0,0),through:p(3,3) },diameter_nm:2,
    };
    let fused = union_round_supports(&[ring,pad(5,1,3),pad(-1,0,1)]).unwrap();
    compare_grid(&fused);
    let polygon = [p(-5,-2),p(4,-3),p(6,3),p(0,5),p(-6,2)];
    compare_grid(&AlgebraicRegion::offset_convex_polygon(&polygon,1).unwrap());
    compare_grid(&AlgebraicRegion::inset_convex_polygon(&polygon,1).unwrap());
}

#[test]
fn same_level_and_same_column_do_not_lose_events_at_shared_endpoints() {
    let a = Region::rectangle([-4,-3],[4,3]).unwrap();
    let b = Region::rectangle([-1,-1],[1,1]).unwrap();
    let s = difference(&a,&b).unwrap();
    let c = region_connectivity(&s).unwrap();
    let mut points = std::vec::Vec::new();
    for y in [-4,-3,-1,0,1,3,4] {
        for x in [-6,-4,-1,0,1,4,6] {
            points.push(p(x,y));
            points.push(p(x,y));
        }
    }
    let old = s.locate_batch(&points).unwrap();
    let result = c.locate_batch(&points).unwrap();
    drop(points);
    assert_eq!(result.len(),98);
    for i in 0..result.len() {
        let hit = result.get(i).unwrap();
        assert_eq!(old.get(i),Some(category(hit)));
        assert_eq!(result.get(i^1),Some(hit));
    }
}

#[test]
fn empty_and_cancelled_queries_preserve_order_and_reason() {
    let r = union_round_supports(&[]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let empty = c.locate_batch(&[]).unwrap();
    assert!(empty.is_empty() && empty.get(0).is_none());
    let outside = c.locate_batch(&[p(0,0),p(-1,4)]).unwrap();
    for i in [0,1] { assert_eq!(outside.get(i),Some(Location::Complement { complement:0 })); }
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = c.locate_batch_with_cancel(&[],stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
