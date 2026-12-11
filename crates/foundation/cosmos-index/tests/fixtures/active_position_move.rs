use cosmos_index::Domain;
fn main() {
    let domain = Domain::<u8>::new(2);
    let position = domain.position(0).unwrap();
    let moved = domain;
    let _ = position.index();
    drop(moved);
}
