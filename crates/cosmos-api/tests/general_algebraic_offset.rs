use cosmos_api::{
    AlgebraicBoundaryPiece::Expanded, AlgebraicBoundaryPieceView::{Arc,Segment},
    AlgebraicPointLocation::{Boundary,Exterior,Interior}, AlgebraicRegion, AlgebraicScalarPart,
    ArcDirection::{Clockwise,Counterclockwise}, CancellationState, DirectedFragment, ErrorCode, Point, RawPoint32, Region,
    Disk, DistanceGeometry, OffsetDistanceOperands, nearest_offset_points, union_disks,
};
use core::cmp::Ordering::{Greater, Less};
#[path="general_algebraic_offset/eighth.rs"]
mod eighth;

fn p(x:i32,y:i32)->Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn line(start:[i32;2],end:[i32;2])->DirectedFragment { DirectedFragment::Segment { start,end } }

fn circle(r:i32,direction:cosmos_api::ArcDirection)->[DirectedFragment;2] {
    let left = [-r,0];
    let right = [r,0];
    [[left,right],[right,left]].map(|[start,end]| DirectedFragment::Arc { start,end,center:[0,0],direction })
}

fn capsule(a:[i32;2],b:[i32;2],v:[i32;2])->[DirectedFragment;4] {
    let shift = |[x,y]:[i32;2],sign:i32| [x+sign*v[0],y+sign*v[1]];
    let [a0,b0,b1,a1] = [shift(a,-1),shift(b,-1),shift(b,1),shift(a,1)];
    [
        line(a0,b0),
        DirectedFragment::Arc { start:b0,end:b1,center:b,direction:Counterclockwise },
        line(b1,a1),
        DirectedFragment::Arc { start:a1,end:a0,center:a,direction:Counterclockwise },
    ]
}

#[test]
fn live_boundary_keeps_original_scale_eighth_degree_intersection() {
    let k=1_000_000;
    let a=capsule([-10*k,10*k],[0,0],[k,k]);
    let b=capsule([4*k,0],[24*k,-10*k],[k,2*k]);
    let source=Region::from_directed_boundaries(&[&a,&b]).unwrap();
    assert_eq!(source.walk_count(),2);
    let offset=AlgebraicRegion::offset_region(&source,k as u32).unwrap();
    drop(source);
    assert_eq!(offset.boundary_walk_count(),1);
    assert_eq!(offset.locate(p(2*k,0)).unwrap(),Interior);
    assert!(matches!(offset.boundary_piece(0),Some(Expanded)));
    assert!(offset.boundary_piece_view(offset.boundary_piece_count()).is_none());
    let mut exact=0;
    for i in 0..offset.boundary_piece_count() {
        if let Some(Arc(a))=offset.boundary_piece_view(i) {
            for [_,y] in a.endpoints {
                if y.source_root_count()==2
                    && y.coefficient(AlgebraicScalarPart::Constant,0).unwrap().sign()==0
                    && y.coefficient(AlgebraicScalarPart::Weight,0).unwrap().sign()<0
                    && y.coefficient(AlgebraicScalarPart::Radicand,3).unwrap().sign()!=0
                {
                    exact+=1;
                }
            }
        }
    }
    assert!(exact>=2,"相交两条端帽应共同读出真八次的下侧顶点");
    eighth::assert_frozen_point(&offset,k);
    assert!(offset.try_to_region().unwrap().is_none());

    // 焊盘中心 (2k,−4k) 在右胶囊轴段的端点法线上，距两段轴均为 √20 k。
    // 右胶囊半径 √5 k 较大，分别扣除外扩和焊盘的 k，净距为 (√5−2)k。
    let pad=union_disks(&[Disk { center:p(2*k,-4*k), diameter_nm:2*k as u32 }]).unwrap();
    let nearest=nearest_offset_points(OffsetDistanceOperands::OffsetLeft(&offset,DistanceGeometry::Region(&pad)))
        .unwrap().unwrap();
    assert_eq!(nearest.distance_nm().compare_integer_nm(236_067).unwrap(),Greater);
    assert_eq!(nearest.distance_nm().compare_integer_nm(236_068).unwrap(),Less);
}

#[test]
fn ring_erosion_of_hole_and_final_center_are_exact() {
    let outer=circle(5,Counterclockwise);
    let hole=circle(2,Clockwise);
    let source=Region::from_directed_boundaries(&[&outer,&hole]).unwrap();
    let partly=AlgebraicRegion::offset_region(&source,1).unwrap();
    assert_eq!(partly.boundary_walk_count(),2);
    assert_eq!(partly.boundary_piece_count(),4);
    assert_eq!(partly.try_to_region().unwrap().unwrap().walk_count(),2);
    for (x,y,expected) in [(0,0,Exterior),(1,0,Boundary),(2,0,Interior),(6,0,Boundary),(7,0,Exterior)] {
        assert_eq!(partly.locate(p(x,y)).unwrap(),expected,"{x},{y}");
    }
    let filled=AlgebraicRegion::offset_region(&source,2).unwrap();
    assert_eq!(filled.boundary_walk_count(),1);
    assert_eq!(filled.locate(p(0,0)).unwrap(),Interior);
}

#[test]
fn diamond_has_same_public_curve_partition_as_convex_offset() {
    let vertices=[[0,-4],[4,0],[0,4],[-4,0]];
    let path=vertices.iter().zip(vertices.iter().cycle().skip(1)).map(|(&a,&b)|line(a,b)).collect::<Vec<_>>();
    let source=Region::from_directed_boundaries(&[&path]).unwrap();
    let general=AlgebraicRegion::offset_region(&source,1).unwrap();
    let points=vertices.map(|[x,y]|p(x,y));
    let compact=AlgebraicRegion::offset_convex_polygon(&points,1).unwrap();
    assert_eq!(general.boundary_piece_count(),compact.boundary_piece_count());
    assert_eq!(general.boundary_piece_count(),8);
    let mut arc_count=0;
    for i in 0..8 {
        if let Some(Arc(_))=general.boundary_piece_view(i) {arc_count+=1;}
    }
    assert_eq!(arc_count,4);
    for [x,y] in [[5,0],[-5,0],[0,5],[0,-5],[4,4],[0,0]] {
        assert_eq!(general.locate(p(x,y)).unwrap(),compact.locate(p(x,y)).unwrap());
    }
}

#[test]
fn nonconvex_notch_collapses_without_leaving_a_false_scar() {
    let points=[[0,0],[10,0],[10,10],[7,10],[7,3],[3,3],[3,10],[0,10]];
    let path:Vec<_>=points.iter().zip(points.iter().cycle().skip(1)).map(|(&a,&b)| line(a,b)).collect();
    let source=Region::from_directed_boundaries(&[&path]).unwrap();
    let original=AlgebraicRegion::offset_region(&source,0).unwrap();
    assert_eq!(original.locate(p(5,6)).unwrap(),Exterior);
    let restored=original.try_to_region().unwrap().unwrap();
    assert!(cosmos_api::symmetric_difference(&source,&restored).unwrap().is_empty());
    let offset=AlgebraicRegion::offset_region(&source,2).unwrap();
    assert_eq!(offset.boundary_walk_count(),1);
    assert_eq!(offset.locate(p(5,6)).unwrap(),Interior);
    assert!(matches!(offset.boundary_piece_view(0),Some(Segment(_)|Arc(_))));
    let cancel=CancellationState::new();
    cancel.request_cancel();
    assert_eq!(AlgebraicRegion::offset_region_with_cancel(&source,2,cancel.token()).err().unwrap().code,ErrorCode::Cancelled);
}

#[test]
fn rational_surviving_carriers_roundtrip_quadratic_junctions() {
    let left=circle(2,Counterclockwise);
    let shift=|r| circle(r,Counterclockwise).map(|piece| {
        let DirectedFragment::Arc {start,end,center,direction}=piece else {unreachable!();};
        DirectedFragment::Arc {start:[start[0]+5,start[1]],end:[end[0]+5,end[1]],center:[center[0]+5,center[1]],direction}
    });
    let right=shift(2);
    let source=Region::from_directed_boundaries(&[&left,&right]).unwrap();
    let wide=AlgebraicRegion::offset_region(&source,1).unwrap();
    let round=wide.try_to_region().unwrap().unwrap();
    let left=circle(3,Counterclockwise);
    let right=shift(3);
    let expected=Region::from_filled_contours(&[&left,&right],cosmos_api::FillRule::NonZero).unwrap();
    assert!(cosmos_api::symmetric_difference(&round,&expected).unwrap().is_empty());
    assert_eq!(wide.boundary_walk_count(),1);
    for i in 0..wide.boundary_piece_count() {
        assert_eq!(wide.boundary_piece_topology(i),Some((0,(i+1)%wide.boundary_piece_count())));
    }
}

#[test]
fn empty_and_zero_radius_keep_the_exact_material() {
    let empty=Region::from_directed_boundaries(&[]).unwrap();
    let offset=AlgebraicRegion::offset_region(&empty,33).unwrap();
    assert!(offset.is_empty());
    assert_eq!(offset.locate(p(0,0)).unwrap(),Exterior);
    assert!(offset.try_to_region().unwrap().unwrap().is_empty());
    let left=circle(3,Counterclockwise);
    let right=left.map(|piece| {
        let DirectedFragment::Arc {start,end,center,direction}=piece else {unreachable!();};
        DirectedFragment::Arc {start:[start[0]+3,start[1]],end:[end[0]+3,end[1]],center:[center[0]+3,center[1]],direction}
    });
    let left=Region::from_directed_boundaries(&[&left]).unwrap();
    let right=Region::from_directed_boundaries(&[&right]).unwrap();
    let lens=cosmos_api::intersect(&left,&right).unwrap();
    let offset=AlgebraicRegion::offset_region(&lens,0).unwrap();
    assert_eq!(offset.locate(p(1,1)).unwrap(),Interior);
    let round=offset.try_to_region().unwrap().unwrap();
    assert!(cosmos_api::symmetric_difference(&lens,&round).unwrap().is_empty());
}

#[test]
fn same_quadrant_endpoints_keep_the_selected_long_arc_and_interior() {
    let (a,b)=([3,4],[4,3]);
    let mut outline=vec![DirectedFragment::Arc {start:a,end:b,center:[0,0],direction:Counterclockwise}];
    let positions=[b,[10,3],[10,12],[-10,12],[-10,10],[5,10],a];
    outline.extend(positions.windows(2).map(|ends|line(ends[0],ends[1])));
    let source=Region::from_directed_boundaries(&[&outline]).unwrap();
    let result=AlgebraicRegion::offset_region(&source,0).unwrap();
    assert_eq!(result.boundary_walk_count(),1);
    assert_eq!(result.locate(p(0,0)).unwrap(),Interior);
    for [x,y] in [[5,0],[0,5],[-5,0],[0,-5]] {
        assert_eq!(result.locate(p(x,y)).unwrap(),Boundary);
    }
    assert_eq!(result.locate(p(6,0)).unwrap(),Exterior);
}

#[test]
fn disjoint_annulus_and_disk_keep_the_hole_and_unbounded_exterior() {
    let outer=circle(5,Counterclockwise);
    let hole=circle(2,Clockwise);
    let island=disk([12,0],2);
    let source=Region::from_directed_boundaries(&[&outer,&hole,&island]).unwrap();
    let result=AlgebraicRegion::offset_region(&source,0).unwrap();
    assert_eq!(result.boundary_walk_count(),3);
    for (x,y,expected) in [(0,0,Exterior),(0,2,Boundary),(0,3,Interior),(8,0,Exterior),
        (12,0,Interior),(12,-2,Boundary)]
    {
        assert_eq!(result.locate(p(x,y)).unwrap(),expected);
    }
}

#[test]
fn two_disjoint_disks_expanded_to_tangency_have_two_material_walks() {
    let left=disk([-3,0],2);
    let right=disk([3,0],2);
    let source=Region::from_directed_boundaries(&[&left,&right]).unwrap();
    let result=AlgebraicRegion::offset_region(&source,1).unwrap();
    assert_eq!((result.boundary_walk_count(),result.boundary_piece_count()),(2,4));
    assert_eq!(result.locate(p(0,0)).unwrap(),Boundary);
    assert_eq!(result.locate(p(0,1)).unwrap(),Exterior);
    assert_eq!(result.locate(p(-3,0)).unwrap(),Interior);
    assert_eq!(result.locate(p(3,0)).unwrap(),Interior);
}

fn disk([x,y]:[i32;2],radius:i32)->[DirectedFragment;2] {
    let [a,b]=[[x-radius,y],[x+radius,y]];
    [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {
        start,end,center:[x,y],direction:Counterclockwise,
    })
}
