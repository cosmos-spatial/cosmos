use cosmos_api::{
    AlgebraicBoundaryPieceView,AlgebraicPointLocation::{Boundary,Exterior,Interior},AlgebraicRegion,
    ArcDirection::{Clockwise,Counterclockwise},CancellationState,ContourClosure::{Closed,Open},
    DirectedContour,DirectedFragment,ErrorCode,ErrorStage,FillRule,IntegerSign,Point,RawPoint32,Region,RegionGeometry,
    RegionRational,WireSet,buffer_points,buffer_points_by_diameter,buffer_points_with_cancel,
    create_point_set_i32,symmetric_difference,
};

fn segment(start:[i32;2],end:[i32;2])->DirectedFragment {DirectedFragment::Segment {start,end}}

fn disk([x,y]:[i32;2],r:i32)->[DirectedFragment;2] {
    let [a,b]=[[x-r,y],[x+r,y]];
    [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {
        start,end,center:[x,y],direction:Counterclockwise,
    })
}

fn p([x,y]:[i32;2])->Point {Point::try_from_i32(RawPoint32::new(x,y)).unwrap()}

fn signed(value:RegionRational<'_>)->(i128,u128) {
    let magnitude=|words:&[u32]|words.iter().enumerate().fold(0u128,|n,(i,&u)|n|(u128::from(u)<<(32*i)));
    let sign=if matches!(value.sign(),IntegerSign::Negative) {-1}else{1};
    (sign*magnitude(value.numerator_limbs()) as i128,magnitude(value.denominator_limbs()))
}

fn exact(a:&Region,b:&Region) {assert!(symmetric_difference(a,b).unwrap().is_empty());}

#[test]
fn point_buffer_crosses_i32_and_keeps_odd_diameter_exact() {
    let points=create_point_set_i32(&[RawPoint32::new(1_000_000_000,-1_000_000_000)]).unwrap();
    let huge=buffer_points(&points,u32::MAX).unwrap();
    assert_eq!((huge.walk_count(),huge.edge_count()),(1,2));
    let ends=[0,1].map(|i|signed(huge.point(i).unwrap().0[0].center()));
    assert_eq!(ends,[(-3_294_967_295,1),(5_294_967_295,1)]);
    for i in 0..2 {
        let RegionGeometry::Arc {radius_squared,..}=huge.edge(i).unwrap().geometry else {panic!("需要解析圆弧")};
        assert_eq!(signed(radius_squared),(i128::from(u32::MAX).pow(2),1));
    }
    let half=buffer_points_by_diameter(&points,3).unwrap();
    drop(points);
    assert_eq!(signed(half.point(0).unwrap().0[0].center()),(1_999_999_997,2));
    let RegionGeometry::Arc {radius_squared,..}=half.edge(0).unwrap().geometry else {panic!("需要解析圆弧")};
    assert_eq!(signed(radius_squared),(9,4));
}

#[test]
fn point_buffer_matches_exact_overlap_tangency_and_general_fill() {
    for (centers,radius) in [
        (&[[0,0],[3,4],[6,8],[12,16],[30,40]][..],5),
        (&[[0,0],[6,0],[3,4]][..],5),
        (&[[0,0],[6,8]][..],5),
    ] {
        let points:Vec<_>=centers.iter().map(|&[x,y]|RawPoint32::new(x,y)).collect();
        let points=create_point_set_i32(&points).unwrap();
        let actual=buffer_points(&points,radius as u32).unwrap();
        let fresh:Vec<_>=centers.iter().map(|&p|disk(p,radius)).collect();
        let contours:Vec<&[DirectedFragment]>=fresh.iter().map(|pieces|pieces.as_slice()).collect();
        exact(&actual,&Region::from_filled_contours(&contours,FillRule::NonZero).unwrap());
        if centers.len()==2 {
            assert_eq!(actual.walk_count(),2);
            assert!((0..actual.point_count()).any(|i| {
                let [x,y]=actual.point(i).unwrap().0;
                x.radical().is_none() && y.radical().is_none() && signed(x.center())==(3,1) && signed(y.center())==(4,1)
            }));
        }
    }
}

#[test]
fn point_buffer_publishes_true_rational_intersections() {
    for (centers,diameter,expected) in [
        ([[0,0],[6,0]],10,[[(3,1),(-4,1)],[(3,1),(4,1)]]),
        ([[0,0],[3,4]],13,[[(-33,10),(28,5)],[(63,10),(-8,5)]]),
        ([[0,4],[6,4]],10,[[(3,1),(0,1)],[(3,1),(8,1)]]),
    ] {
        let points=create_point_set_i32(&centers.map(|[x,y]|RawPoint32::new(x,y))).unwrap();
        let result=buffer_points_by_diameter(&points,diameter).unwrap();
        assert_eq!((result.point_count(),result.edge_count(),result.walk_count()),(2,2,1));
        for (i,wanted) in expected.into_iter().enumerate() {
            let axes=result.point(i).unwrap().0;
            assert!(axes.iter().all(|v|v.radical().is_none()));
            assert_eq!(axes.map(|v|signed(v.center())),wanted);
        }
    }
}

#[test]
fn diagonal_point_buffer_keeps_a_radical_from_full_u128_geometry() {
    let centers=[[-1_000_000_000,-1_000_000_000],[1_000_000_000,1_000_000_000]];
    let points=create_point_set_i32(&centers.map(|[x,y]|RawPoint32::new(x,y))).unwrap();
    let result=buffer_points(&points,u32::MAX).unwrap();
    assert_eq!((result.point_count(),result.edge_count()),(2,2));
    let room=i128::from(2*u64::from(u32::MAX)).pow(2)-8_000_000_000_000_000_000;
    assert!(u128::try_from(room).unwrap()*4_000_000_000_000_000_000>i128::MAX as u128);
    for i in 0..2 {
        let [x,y]=result.point(i).unwrap().0;
        for coordinate in [x,y] {
            assert_eq!(signed(coordinate.center()),(0,1));
            let (_,root)=coordinate.radical().unwrap();
            let (n,d)=signed(root);
            assert_eq!(8*n,room*i128::try_from(d).unwrap());
        }
        let [bx,by]=[x,y].map(|coordinate|matches!(coordinate.radical().unwrap().0,cosmos_api::QuadraticBranch::Positive));
        assert_eq!([bx,by],[i!=0,i==0]);
    }
}

#[test]
fn open_capsule_survives_input_release_and_half_radius() {
    let line=[segment([0,0],[8,0])];
    let wire=WireSet::from_directed_contours(&[DirectedContour {fragments:&line,closure:Open}]).unwrap();
    let wide=wire.buffer(2).unwrap();
    let half=wire.buffer_by_diameter(3).unwrap();
    drop(wire);
    let outline=[
        segment([0,-2],[8,-2]),
        DirectedFragment::Arc {start:[8,-2],end:[8,2],center:[8,0],direction:Counterclockwise},
        segment([8,2],[0,2]),
        DirectedFragment::Arc {start:[0,2],end:[0,-2],center:[0,0],direction:Counterclockwise},
    ];
    assert_eq!((wide.boundary_walk_count(),wide.boundary_piece_count()),(1,4));
    exact(&wide.try_to_region().unwrap().unwrap(),&Region::from_directed_boundaries(&[&outline]).unwrap());
    assert_eq!(wide.locate(p([-2,0])).unwrap(),Boundary);
    assert_eq!(half.locate(p([-1,0])).unwrap(),Interior);
    assert_eq!(half.locate(p([-2,0])).unwrap(),Exterior);
    let circle= (0..half.boundary_piece_count()).find_map(|i|match half.boundary_piece_view(i) {
        Some(AlgebraicBoundaryPieceView::Arc(arc))=>Some(arc),_=>None,
    }).unwrap();
    let raw=circle.radius.coefficient(cosmos_api::AlgebraicScalarPart::Constant,0).unwrap();
    assert_eq!((raw.sign(),raw.numerator_limbs(),raw.denominator_limbs()),(1,&[3][..],&[2][..]));
}

#[test]
fn full_circle_and_open_semicircle_keep_radial_geometry() {
    let outer=disk([0,0],5);
    let wire=WireSet::from_directed_contours(&[DirectedContour {fragments:&outer,closure:Closed}]).unwrap();
    let smaller=wire.buffer(2).unwrap();
    assert_eq!(smaller.boundary_walk_count(),2);
    assert_eq!(smaller.locate(p([0,0])).unwrap(),Exterior);
    let merged=wire.buffer(5).unwrap();
    assert_eq!(merged.boundary_piece_count(),2);
    exact(&merged.try_to_region().unwrap().unwrap(),&Region::from_directed_boundaries(&[&disk([0,0],10)]).unwrap());
    assert_eq!(merged.locate(p([0,0])).unwrap(),Interior);

    let half=[DirectedFragment::Arc {start:[5,0],end:[-5,0],center:[0,0],direction:Counterclockwise}];
    let reversed=[DirectedFragment::Arc {start:[-5,0],end:[5,0],center:[0,0],direction:Clockwise}];
    let a=WireSet::from_directed_contours(&[DirectedContour {fragments:&half,closure:Open}]).unwrap();
    let b=WireSet::from_directed_contours(&[DirectedContour {fragments:&reversed,closure:Open}]).unwrap();
    let [a,b]=[a.buffer(1).unwrap(),b.buffer(1).unwrap()];
    assert!(AlgebraicRegion::symmetric_difference((&a,&b)).unwrap().is_empty());
    assert_eq!(a.locate(p([0,5])).unwrap(),Interior);
    assert_eq!(a.locate(p([0,-5])).unwrap(),Exterior);
    assert_eq!(a.locate(p([-5,-1])).unwrap(),Boundary);

    let window=Region::rectangle([-10,1],[10,10]).unwrap();
    let derived=wire.intersect_region(&window).unwrap().buffer(1).unwrap();
    assert!(derived.try_to_region().unwrap().is_none());
    assert_eq!(derived.locate(p([0,5])).unwrap(),Interior);
    assert_eq!(derived.locate(p([0,-5])).unwrap(),Exterior);
}

#[test]
fn support_direction_and_branch_use_the_same_union() {
    let stem=[segment([0,0],[8,8])];
    let reverse=[segment([6,6],[2,2])];
    let branch=[segment([4,4],[4,10])];
    let distant=[segment([25,1],[25,6])];
    let build=|chains:&[&[DirectedFragment]]| {
        let declared:Vec<_>=chains.iter().map(|&f|DirectedContour {fragments:f,closure:Open}).collect();
        WireSet::from_directed_contours(&declared).unwrap()
    };
    let plain=build(&[&stem,&branch,&distant]).buffer(2).unwrap();
    let repeat=build(&[&stem,&reverse,&branch,&distant]).buffer(2).unwrap();
    assert_eq!(repeat.boundary_walk_count(),2);
    assert!(repeat.try_to_region().unwrap().is_none());
    assert!(AlgebraicRegion::symmetric_difference((&plain,&repeat)).unwrap().is_empty());
    assert_eq!(repeat.locate(p([4,4])).unwrap(),Interior);
    assert_eq!(repeat.locate(p([11,8])).unwrap(),Exterior);
}

#[test]
fn empty_zero_and_cancellation_keep_the_dimensional_contract() {
    let points=create_point_set_i32(&[RawPoint32::new(0,0)]).unwrap();
    let line=[segment([0,0],[2,0])];
    let wire=WireSet::from_directed_contours(&[DirectedContour {fragments:&line,closure:Open}]).unwrap();
    let empty=WireSet::from_directed_contours(&[]).unwrap();
    assert!(empty.buffer(1).unwrap().is_empty() && wire.buffer(0).unwrap().is_empty());
    assert!(buffer_points(&cosmos_api::PointSet::default(),1).unwrap().is_empty());
    assert!(buffer_points(&points,0).unwrap().is_empty());
    let cancel=CancellationState::new();
    cancel.request_cancel();
    let token=cancel.token();
    for error in [
        wire.buffer_with_cancel(2,token).err().unwrap(),
        wire.buffer_with_cancel(0,token).err().unwrap(),
        buffer_points_with_cancel(&points,0,token).err().unwrap(),
        buffer_points_with_cancel(&points,2,token).err().unwrap(),
    ] {
        assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation),None));
    }

    let separate=[segment([6,0],[9,0])];
    let touching=WireSet::from_directed_contours(&[
        DirectedContour {fragments:&line,closure:Open},DirectedContour {fragments:&separate,closure:Open},
    ]).unwrap().buffer(2).unwrap();
    assert_eq!(touching.boundary_walk_count(),2);
    assert_eq!(touching.locate(p([4,0])).unwrap(),Boundary);
}
