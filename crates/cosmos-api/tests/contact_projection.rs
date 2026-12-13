use cosmos_api::{
    CancellationToken, LineProjectionFrame as Frame, OrdinaryIntersection, Region, intersect_ordinary, unite,
};

fn rect(a: i32,b: i32,c: i32,d: i32) -> Region { Region::rectangle([a,b],[c,d]).unwrap() }

fn mixed() -> OrdinaryIntersection {
    let left=unite(&rect(0,0,4,4),&unite(&rect(10,0,12,2),&rect(20,0,22,2)).unwrap()).unwrap();
    let right=unite(&rect(2,2,6,6),&unite(&rect(12,0,14,2),&rect(22,2,24,4)).unwrap()).unwrap();
    intersect_ordinary(&left,&right).unwrap()
}

#[test]
fn projecting_the_whole_intersection_keeps_the_area_the_side_and_the_corner() {
    let input=mixed();
    assert_eq!(input.contact_curves().curve_count(),1);
    assert_eq!(input.isolated_points().point_count(),1);
    let (x,cost)=input.project_onto_line_with_cost(Frame::from_integers([0,0],[1,0]),CancellationToken::empty())
        .expect("点线面各自贡献投影");
    assert_eq!(cost.projected_edge_count,5);
    assert_eq!(x.interval_count(),3);
    for (id,(a,b)) in [(2,4),(12,12),(22,22)].into_iter().enumerate() {
        let v=x.interval(id).unwrap();
        assert_eq!(v.is_point,a==b);
        assert_eq!(v.start.center().numerator_limbs(),[a]);
        assert_eq!(v.end.center().numerator_limbs(),[b]);
    }
}

use cosmos_api::{
    CancellationState, DirectedFragment::Segment, Disk, ErrorCode, ErrorStage, IntegerSign, LineProjection,
    Point, ProjectionRational as Ratio, QuadraticBranch, RawPoint32, create_point_set_i32,
    difference, intersect, union_disks,
};

fn disk() -> Region {
    let center=Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    union_disks(&[Disk {center,diameter_nm:10}]).unwrap()
}

fn ratio(value:cosmos_api::RegionRational<'_>) -> (i128,u128) {
    let n=|words:&[u32]| words.iter().rev().fold(0u128,|a,&b|
        a.checked_mul(1u128<<32).unwrap().checked_add(u128::from(b)).unwrap());
    let sign=match value.sign() {IntegerSign::Negative=> -1, IntegerSign::Zero=>0, IntegerSign::Positive=>1};
    (sign*i128::try_from(n(value.numerator_limbs())).unwrap(),n(value.denominator_limbs()))
}

fn rational_ranges(proj:&LineProjection) -> Vec<((i128,u128),(i128,u128))> {
    (0..proj.interval_count()).map(|i|{
        let item=proj.interval(i).unwrap();
        assert!(item.start.radical().is_none() && item.end.radical().is_none());
        let pair=(ratio(item.start.center()),ratio(item.end.center()));
        assert_eq!(item.is_point,pair.0==pair.1);
        pair
    }).collect()
}

#[test]
fn projected_parts_touch_and_the_point_is_swallowed_by_their_closed_union() {
    let f=Frame::from_integers([0,0],[0,1]);
    let (area,side,corner,whole)={
        let input=mixed();
        (input.area().project_onto_line(f).unwrap(),input.contact_curves().project_onto_line(f).unwrap(),
         input.isolated_points().project_onto_line(f).unwrap(),input.project_onto_line(f).unwrap())
    };
    assert_eq!(rational_ranges(&area),[((2,1),(4,1))]);
    assert_eq!(rational_ranges(&side),[((0,1),(2,1))]);
    assert_eq!(rational_ranges(&corner),[((2,1),(2,1))]);
    assert_eq!(rational_ranges(&whole),[((0,1),(4,1))]);
    let back=mixed().project_onto_line(Frame::from_integers([3,0],[-2,0])).unwrap();
    assert_eq!(rational_ranges(&back),[((-19,2),(-19,2)),((-9,2),(-9,2)),((-1,2),(1,2))]);
}

#[test]
fn the_contact_arc_supplies_its_interior_extremum() {
    let disk=disk();
    let upper=difference(&rect(-9,0,9,9),&disk).unwrap();
    let pair=intersect_ordinary(&disk,&upper).unwrap();
    assert!(pair.area().is_empty());
    assert!(pair.contact_curves().curve_count()>0);
    let f=Frame::from_integers([0,0],[1,1]);
    for proj in [pair.project_onto_line(f).unwrap(),pair.contact_curves().project_onto_line(f).unwrap()] {
        assert_eq!(proj.interval_count(),1);
        let item=proj.interval(0).unwrap();
        assert!(!item.is_point);
        assert_eq!(ratio(item.start.center()),(-5,2));
        assert!(item.start.radical().is_none());
        let (branch,root)=item.end.radical().unwrap();
        assert!(matches!(branch,QuadraticBranch::Positive));
        assert_eq!(ratio(item.end.center()),(0,1));
        assert_eq!(ratio(root),(25,2));
    }
}

fn triangle(p:[[i32;2];3]) -> Region {
    let edges=core::array::from_fn::<_,3,_>(|i|Segment{start:p[i],end:p[(i+1)%3]});
    Region::from_directed_boundaries(&[&edges]).unwrap()
}

#[test]
fn opposite_quadratic_points_coincide_on_the_normal_but_separate_along_the_chord() {
    let disk=disk();
    let left=intersect(&triangle([[-9,-9],[9,9],[-9,9]]),&disk).unwrap();
    let right=difference(&triangle([[-9,-9],[9,-9],[9,9]]),&disk).unwrap();
    let pair=intersect_ordinary(&left,&right).unwrap();
    assert_eq!(pair.isolated_points().point_count(),2);
    assert_eq!(pair.contact_curves().curve_count(),0);
    assert!(pair.area().is_empty());
    let normal=Frame::from_integers([0,0],[1,-1]);
    let (proj,cost)=pair.isolated_points().project_onto_line_with_cost(normal,CancellationToken::empty()).unwrap();
    assert_eq!(cost.projected_edge_count,0);
    assert_eq!(rational_ranges(&proj),[((0,1),(0,1))]);
    let along=Frame::from_integers([0,0],[2,1]);
    let projected=pair.project_onto_line(along).unwrap();
    assert_eq!(projected.interval_count(),2);
    for id in 0..2 {
        let item=projected.interval(id).unwrap();
        assert!(item.is_point);
        for value in [item.start,item.end] {
            assert_eq!(ratio(value.center()),(0,1));
            let (sign,root)=value.radical().unwrap();
            assert_eq!(matches!(sign,QuadraticBranch::Positive),id==1);
            assert_eq!(ratio(root),(9,2));
        }
    }
}

#[test]
fn integer_points_use_the_supplied_fractional_frame_and_preserve_its_limbs() {
    let projected={
        let set=create_point_set_i32(&[RawPoint32::new(-5,2),RawPoint32::new(1,-3),
            RawPoint32::new(-5,9),RawPoint32::new(1,-3)]).unwrap();
        let zero=Ratio {sign:IntegerSign::Zero,numerator:&[],denominator:&[1]};
        let half=Ratio {sign:IntegerSign::Positive,numerator:&[1],denominator:&[2]};
        let f=Frame::from_limbs([half,zero],[half,zero]);
        f.project_points(&set).unwrap()
    };
    assert_eq!(rational_ranges(&projected),[((-11,1),(-11,1)),((1,1),(1,1))]);
    assert_eq!(ratio(projected.frame().unwrap().origin[0]),(1,2));
}

#[test]
fn an_empty_source_still_checks_the_frame_and_observes_cancel_first() {
    let set=create_point_set_i32(&[]).unwrap();
    let x=rect(0,0,1,1);
    let empty=intersect_ordinary(&x,&rect(3,4,8,9)).unwrap();
    let axis=Frame::from_integers([1,-1],[0,2]);
    for projection in [axis.project_points(&set).unwrap(),empty.project_onto_line(axis).unwrap(),
        empty.contact_curves().project_onto_line(axis).unwrap(),empty.isolated_points().project_onto_line(axis).unwrap()] {
        assert!(projection.is_empty());
        assert_eq!(ratio(projection.frame().unwrap().origin[1]),(-1,1));
    }
    let bad=Frame::from_integers([0,0],[0,0]);
    assert_eq!(bad.project_points(&set).err().unwrap().code,ErrorCode::ContractMismatch);
    let stop=CancellationState::new();
    stop.request_cancel();
    let err=empty.project_onto_line_with_cancel(bad,stop.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
