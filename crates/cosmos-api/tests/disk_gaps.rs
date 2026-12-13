use cosmos_api::{
    Disk, DiskBoundaryGap::*, DiskPlacement::*, Point, RawPoint32, Region, region_connectivity,
};

fn disk(x:i32,y:i32,diameter_nm:u32) -> Disk {
    Disk { center:Point::try_from_i32(RawPoint32::new(x,y)).unwrap(),diameter_nm }
}

use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicRegion, CancellationState, DistanceGeometry,
    ErrorCode, ErrorStage, RegionConnectivity, nearest_algebraic_points, union_disks,
};

/// 对照单独构造的闭盘和已发布真边界之间的精确最近点对，检查区间两端。
fn compare(c:&RegionConnectivity<'_>,probes:&[Disk],limit:u32) {
    let got = c.disk_boundary_gaps(probes,limit).unwrap();
    let rows = got.placements();
    let expected = c.classify_disks(probes).unwrap();
    assert_eq!(got.limit_nm(),limit);
    for (i,&d) in probes.iter().enumerate() {
        assert_eq!(rows.get(i),expected.get(i));
        assert_eq!(rows.center(i),expected.center(i));
        let area = union_disks(&[d]).unwrap();
        let nearest = nearest_algebraic_points(
            Geo::Boundary(c.input()),DistanceGeometry::Region(&area).into(),
        ).unwrap();
        let value = got.get(i).unwrap();
        let Some(pair) = nearest else { assert_eq!(value,NoPair); continue; };
        let cmp = |m:u32| pair.distance_nm().compare_integer_nm(u64::from(m)).unwrap();
        match value {
            NoPair => panic!("确有点对"),
            ExactNm(m) => { assert!(m<=limit); assert_eq!(cmp(m),Equal); }
            BetweenNm { lower_nm:m } => {
                assert!(m<limit);
                assert_eq!((cmp(m),cmp(m+1)),(Greater,Less));
            }
            BeyondLimit => assert_eq!(cmp(limit),Greater),
        }
    }
}

#[test]
fn inner_and_outer_rims_constrain_both_sides_and_swallowed_edges_have_zero_gap() {
    let outer = Region::rectangle([-10,-10],[10,10]).unwrap();
    let inner = union_disks(&[disk(0,0,10)]).unwrap();
    let wide = AlgebraicRegion::offset_region(&outer,2).unwrap();
    let ring = AlgebraicRegion::difference((&wide,&inner)).unwrap();
    let c = region_connectivity(&ring).unwrap();
    let probes = [
        disk(0,0,0),disk(0,0,4),disk(0,0,10),disk(0,0,11),disk(0,0,60),
        disk(3,4,1),disk(6,8,1),disk(7,0,4),disk(12,12,1),disk(17,15,2),
    ];
    for limit in [0,1,3,10] { compare(&c,&probes,limit); }
    let gaps = c.disk_boundary_gaps(&probes,3).unwrap();
    assert_eq!(gaps.get(1),Some(ExactNm(3)));
    assert_eq!(gaps.placements().get(2),Some(Touches));
    assert_eq!(gaps.placements().get(4),Some(Straddles));
    assert_eq!(gaps.get(4),Some(ExactNm(0)));
    assert_eq!(gaps.placements().get(7),Some(CoveredWithContact));
}

#[test]
fn an_irrational_endpoint_keeps_the_strict_interval() {
    let corners = [(0,0),(10,0),(0,10)].map(|(x,y)| disk(x,y,0).center);
    let target = AlgebraicRegion::inset_convex_polygon(&corners,1).unwrap();
    let c = region_connectivity(&target).unwrap();
    // 最近点 (1,9−√2)，间距为 1+√2−D/2。
    let d = [1,2,4,5].map(|d| disk(1,10,d));
    compare(&c,&d,3);
    let gaps = c.disk_boundary_gaps(&d,2).unwrap();
    for (i,expected) in [BetweenNm { lower_nm:1 },BetweenNm { lower_nm:1 },
        BetweenNm { lower_nm:0 },ExactNm(0)].into_iter().enumerate() {
        assert_eq!(gaps.get(i),Some(expected));
    }
}

#[test]
fn extreme_diameters_and_search_boxes_need_more_than_one_word() {
    let r = union_disks(&[disk(-1_000_000_000,-1_000_000_000,1)]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let probes = [
        disk(1_000_000_000,-1_000_000_000,1),disk(1_000_000_000,1_000_000_000,u32::MAX),
        disk(1_000_000_000,1_000_000_000,1),
    ];
    let rows = c.disk_boundary_gaps(&probes,u32::MAX).unwrap();
    assert_eq!(rows.get(0),Some(ExactNm(1_999_999_999)));
    assert_eq!(rows.get(1),Some(BetweenNm { lower_nm:680_943_476 }));
    assert_eq!(rows.get(2),Some(BetweenNm { lower_nm:2_828_427_123 }));
    compare(&c,&probes,u32::MAX);
    let r = c.disk_boundary_gaps(&probes,1_999_999_999).unwrap();
    assert_eq!(r.get(0),Some(ExactNm(1_999_999_999)));
    assert_eq!(r.get(2),Some(BeyondLimit));
}

#[test]
fn missing_endpoints_empty_input_and_cancelled_entry_are_separate() {
    let target = union_disks(&[]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let empty = c.disk_boundary_gaps(&[],0).unwrap();
    assert!(empty.placements().is_empty() && empty.get(0).is_none());
    let rows = {
        let probes = vec![disk(0,0,1),disk(1,0,0)];
        c.disk_boundary_gaps(&probes,u32::MAX).unwrap()
    };
    assert_eq!((rows.get(0),rows.get(1)),(Some(NoPair),Some(NoPair)));
    assert_eq!((rows.placements().get(0),rows.placements().get(1)),(Some(Disjoint),Some(Empty)));
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = c.disk_boundary_gaps_with_cancel(&[],0,stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn exact_half_nanometre_and_beyond_are_distinct_on_both_sides() {
    let area = Region::rectangle([0,0],[20,20]).unwrap();
    let index = region_connectivity(&area).unwrap();
    let report = index.disk_boundary_gaps(&[
        disk(10,10,10),disk(10,10,11),disk(-10,10,9),disk(-10,10,10),
        disk(0,0,1),disk(10,10,20),disk(10,10,0),disk(10,10,10),
    ],5).expect("同一批盘的径向余量");
    assert_eq!(report.limit_nm(),5);
    let expected = [
        ExactNm(5),BetweenNm { lower_nm:4 },BeyondLimit,ExactNm(5),
        ExactNm(0),ExactNm(0),NoPair,ExactNm(5),
    ];
    assert_eq!(report.placements().len(),expected.len());
    for (i,value) in expected.into_iter().enumerate() { assert_eq!(report.get(i),Some(value)); }
    assert_eq!(report.placements().get(0),Some(StrictlyInside));
    assert_eq!(report.placements().get(3),Some(Disjoint));
    assert_eq!(report.placements().get(4),Some(Straddles));
    assert_eq!(report.placements().get(5),Some(CoveredWithContact));
    assert_eq!(report.placements().get(6),Some(Empty));
    assert_eq!(report.get(expected.len()),None);
    assert_eq!(report.get(usize::MAX),None);
}
