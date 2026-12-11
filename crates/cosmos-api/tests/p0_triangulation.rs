use cosmos_api::{MeshDimension, Point, RawPoint32, Triangulation, create_point_set_i32, delaunay};
use cosmos_api::{CancellationState, ErrorCode, ErrorStage, PointSet, delaunay_with_cancel};

#[path = "p0_triangulation/material.rs"]
mod material;

fn cloud(input: &[[i32; 2]]) -> Triangulation {
    let raw: Vec<_> = input.iter().map(|&[x,y]| RawPoint32::new(x,y)).collect();
    delaunay(&create_point_set_i32(&raw).unwrap()).unwrap()
}

#[test]
fn precoordinated_cancellation_reports_input_validation() {
    let state = CancellationState::new();
    state.request_cancel();
    let plain = delaunay_with_cancel(&PointSet::default(), state.token()).err().unwrap();
    let constrained = cosmos_api::constrained_delaunay_with_cancel(cosmos_api::CdtInput { outer: &[], holes: &[] }, state.token()).err().unwrap();
    for error in [plain, constrained] {
        assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));
    }
}

fn area2([a,b,c]: [Point;3]) -> i128 {
    let x = |p: Point| i128::from(p.x());
    let y = |p: Point| i128::from(p.y());
    (x(b)-x(a)) * (y(c)-y(a)) - (x(c)-x(a)) * (y(b)-y(a))
}

fn areas(mesh: &Triangulation) -> i128 {
    let mut total = 0;
    for id in 0..mesh.triangle_count() {
        let t = mesh.triangle(id).unwrap();
        let area = area2(t.vertices.map(|v| mesh.point(v as usize).unwrap()));
        assert!(area > 0);
        if t.material { total += area; }
        for (side, neighbor) in t.neighbors.iter().enumerate() {
            let Some(neighbor) = neighbor else { continue; };
            let back = mesh.triangle(neighbor.triangle as usize).unwrap().neighbors[neighbor.side as usize].unwrap();
            assert_eq!((back.triangle, usize::from(back.side)), (id as u32, side));
        }
    }
    total
}

#[test]
fn empty_single_collinear_and_nearly_collinear() {
    for (sites, dimension, count, edges) in [
        (&[][..], MeshDimension::Empty, 0, 0),
        (&[[1,2],[1,2]][..], MeshDimension::Point, 1, 0),
        (&[[3,8],[-2,-2],[-1,0],[0,2],[1,4]][..], MeshDimension::Line, 5, 4),
    ] {
        let mesh = cloud(sites);
        assert_eq!((mesh.dimension(), mesh.point_count(), mesh.edge_count(), mesh.triangle_count()), (dimension,count,edges,0));
        for edge in 0..edges {
            let e = mesh.edge(edge).unwrap();
            assert_eq!(e.vertices, [edge as u32, edge as u32 + 1]);
            assert_eq!(e.triangles, [None;2]);
        }
    }
    let m = 1_000_000_000;
    let mesh = cloud(&[[-m,-m],[m,m-1],[m-1,m-2]]);
    assert_eq!((mesh.dimension(), mesh.edge_count(), mesh.triangle_count(), areas(&mesh)), (MeshDimension::Area,3,1,1));
}

#[test]
fn twelve_cocircular_sites_have_nine_zero_dual_edges() {
    let mesh = cloud(&[[5,0],[-5,0],[0,5],[0,-5],[3,4],[-3,4],[3,-4],[-3,-4],[4,3],[-4,3],[4,-3],[-4,-3]]);
    assert_eq!((mesh.point_count(),mesh.edge_count(),mesh.triangle_count()), (12,21,10));
    let mut zero_dual = 0;
    for e in 0..mesh.edge_count() {
        let edge = mesh.edge(e).unwrap();
        let [Some(a),Some(b)] = edge.triangles else { continue; };
        for id in [a,b] {
            for v in mesh.triangle(id as usize).unwrap().vertices {
                let p = mesh.point(v as usize).unwrap();
                assert_eq!(p.x().pow(2) + p.y().pow(2), 25);
            }
        }
        zero_dual += 1;
    }
    assert_eq!(zero_dual,9);
    assert!(areas(&mesh) > 0);
}
