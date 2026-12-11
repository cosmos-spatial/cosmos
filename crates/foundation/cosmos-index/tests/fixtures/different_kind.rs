use cosmos_index::Domain;
struct Vertex;
struct Edge;
fn main() {
    let vertices = Domain::<Vertex>::new(2);
    let edges = Domain::<Edge>::new(2);
    let _ = edges.resolve(vertices.position(0).unwrap());
}
