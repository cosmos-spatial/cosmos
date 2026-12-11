use super::areas;
use cosmos_api::{CancellationState, CdtInput, ErrorCode, Point, RawPoint32, Triangulation, constrained_delaunay, constrained_delaunay_with_cancel};

fn polygon(sites: &[[i32;2]]) -> Vec<Point> {
    sites.iter().map(|&[x,y]| Point::try_from_i32(RawPoint32::new(x,y)).unwrap()).collect()
}

fn check_sources(mesh: &Triangulation, rings: &[&[Point]]) {
    let mut found: Vec<_> = rings.iter().map(|r| vec![false;r.len()]).collect();
    for i in 0..mesh.edge_count() {
        let edge = mesh.edge(i).unwrap();
        let Some(source) = edge.constraint else { continue; };
        let ring = rings[source.ring as usize];
        let index = source.edge as usize;
        let segment = [ring[index],ring[(index+1)%ring.len()]];
        let [a,b] = edge.vertices.map(|v| mesh.point(v as usize).unwrap());
        assert!([a,b] == segment || [b,a] == segment);
        let [left,right] = edge.triangles.map(|id| id.is_some_and(|t| mesh.triangle(t as usize).unwrap().material));
        assert_eq!((left,right), (source.material_left, !source.material_left));
        let seen = &mut found[source.ring as usize][index];
        assert!(!*seen);
        *seen = true;
    }
    assert!(found.iter().flatten().all(|&seen| seen));
}

#[test]
fn rectangular_frame_has_eight_material_triangles() {
    let outer = polygon(&[[0,0],[0,20],[20,20],[20,0]]);
    let hole = polygon(&[[6,6],[14,6],[14,14],[6,14]]);
    let mesh = constrained_delaunay(CdtInput { outer:&outer, holes:&[&hole] }).unwrap();
    assert_eq!((mesh.point_count(),mesh.material_triangle_count(),mesh.triangle_count(),areas(&mesh)),(8,8,10,672));
    check_sources(&mesh,&[&outer,&hole]);
    drop((outer,hole));
    assert_eq!(mesh.material_triangle_count(),8);
}

#[test]
fn crossing_touching_and_incorrect_holes_are_rejected() {
    let outer = polygon(&[[0,0],[20,0],[20,20],[0,20]]);
    let cases = [
        (&[[10,0],[14,6],[6,6]][..], &[][..]),
        (&[[5,5],[15,5],[15,15],[5,15]][..], &[[6,6],[7,6],[6,7]][..]),
        (&[[21,1],[22,1],[22,2],[21,2]][..], &[][..]),
        (&[[5,5],[15,5],[15,15],[5,15]][..], &[[6,6],[16,6],[16,16],[6,16]][..]),
        (&[[1,1],[3,1],[3,3],[1,3]][..], &[[1,3],[3,3],[3,5],[1,5]][..]),
    ];
    for (a, b) in cases {
        let [a,b] = [a,b].map(polygon);
        let holes = [&a[..], &b[..]];
        let count = if b.is_empty() { 1 } else { 2 };
        let error = constrained_delaunay(CdtInput { outer:&outer,holes:&holes[..count] }).err().unwrap();
        assert_eq!(error.code, ErrorCode::ContractMismatch);
    }
    for points in [
        &[[0,0],[10,0],[0,10],[10,10],[0,15]][..],
        &[[0,0],[10,0],[6,0],[10,10],[0,10]][..],
    ] {
        let outer = polygon(points);
        assert_eq!(constrained_delaunay(CdtInput { outer:&outer,holes:&[] }).err().unwrap().code, ErrorCode::ContractMismatch);
    }
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(constrained_delaunay_with_cancel(CdtInput { outer:&[],holes:&[] },state.token()).err().unwrap().code, ErrorCode::Cancelled);
}

#[test]
fn separated_holes_and_concave_outline() {
    let outer = polygon(&[[0,0],[1200,0],[1200,1000],[723,1000],[723,901],[722,900],[723,899],[723,850],[720,850],[720,1000],[0,1000]]);
    let mut pockets = Vec::new();
    for y in 0..8 {
        for x in 0..12 {
            let [a,b] = [35+95*x+3*(y%2),30+90*y];
            pockets.push(polygon(&[[a,b],[a+21,b+3],[a+22,b+24],[a+3,b+20]]));
        }
    }
    pockets.push(polygon(&[[719,900],[718,901],[718,899]]));
    let holes: Vec<_> = pockets.iter().map(Vec::as_slice).collect();
    let input = CdtInput { outer:&outer,holes:&holes };
    let start = std::time::Instant::now();
    let mesh = constrained_delaunay(std::hint::black_box(input)).unwrap();
    let ns = start.elapsed().as_nanos();
    let raw_area = |ring: &[Point]| (0..ring.len()).map(|i| {
        let [a,b] = [ring[i],ring[(i+1)%ring.len()]];
        i128::from(a.x())*i128::from(b.y()) - i128::from(a.y())*i128::from(b.x())
    }).sum::<i128>().abs();
    assert_eq!((mesh.point_count(),mesh.material_triangle_count(),areas(&mesh)), (398,590,raw_area(&outer)-holes.iter().map(|h| raw_area(h)).sum::<i128>()));
    let rings: Vec<_> = std::iter::once(&outer[..]).chain(holes).collect();
    check_sources(&mesh,&rings);
    assert!(mesh.cost().recovery_flips > 0 && mesh.cost().lawson_attempts < 100);
    // (719,900) 到 (722,900) 的直径盘为空，起网必须连两点。x=720 的真实约束横穿该边。
    let original: Vec<_> = rings.iter().flat_map(|ring| ring.iter().map(|p| [p.x(),p.y()])).collect();
    let ordinary = super::cloud(&original);
    let crosses = |mesh: &Triangulation| (0..mesh.edge_count()).any(|id| {
        let [a,b] = mesh.edge(id).unwrap().vertices.map(|v| {
            let p = mesh.point(v as usize).unwrap(); [p.x(),p.y()]
        });
        [a,b] == [[719,900],[722,900]] || [b,a] == [[719,900],[722,900]]
    });
    assert!(crosses(&ordinary));
    assert!(!crosses(&mesh));
    println!("固定 97 孔与凹口外环，{} 边，{} 有限三角，590 材料三角，单次 {ns} ns，构网操作 {:?}",
        mesh.edge_count(),mesh.triangle_count(),mesh.cost());
}

#[test]
fn constrained_corridor_restores_a_strictly_illegal_free_edge() {
    let outer = polygon(&[[0,0],[60,0],[60,60],[21,60],[21,21],[18,18],[21,15],[21,9],[12,9],[12,60],[0,60]]);
    let a = polygon(&[[9,18],[6,21],[6,15]]);
    let b = polygon(&[[22,20],[23,21],[22,22]]);
    let mesh = constrained_delaunay(CdtInput { outer:&outer, holes:&[&a,&b] }).unwrap();
    assert_eq!((mesh.point_count(),mesh.edge_count(),mesh.triangle_count(),mesh.material_triangle_count(),areas(&mesh)), (17,42,26,19,6280));
    assert!(mesh.cost().recovery_flips > 0 && mesh.cost().lawson_flips > 0);
    check_sources(&mesh,&[&outer,&a,&b]);
}
