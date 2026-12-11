use cosmos_api::{Disk, Point, RawPoint32, Region, RegionComponentKind, RegionIntersectionDimension as Dim,
    difference, intersect, intersection_dimension, union_disks, unite};

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn bulk(extra: &[Disk]) -> Region {
    let input: Vec<_> = (0..64).map(|i| disk(100 + 4*i, 100, 2)).chain(extra.iter().copied()).collect();
    union_disks(&input).unwrap()
}

#[test]
fn separate_union_public_keeps_mixed_edges_roots_and_boolean_reentry() {
    let from_circles = bulk(&[disk(0, 0, 5), disk(4, 1, 7)]);
    let from_rectangle = Region::rectangle([-25, -50], [-4, -41]).unwrap();
    for (left, right) in [(&from_circles, &from_rectangle), (&from_rectangle, &from_circles)] {
        let result = unite(left, right).unwrap();
        assert_eq!((result.point_count(), result.edge_count(), result.walk_count(), result.component_count()), (134, 134, 66, 67));
        let roots = (0..result.point_count()).filter(|&id| result.point(id).unwrap().0.iter().any(|axis| axis.radical().is_some())).count();
        assert_eq!(roots, 2);
        let again = intersect(&result, &from_rectangle).unwrap();
        assert_eq!(again.edge_count(), 4);
        assert!(difference(&from_rectangle, &again).unwrap().is_empty());
    }
}

#[test]
fn separate_union_public_large_contacts_nesting_and_holes_keep_general_semantics() {
    let baseline = bulk(&[]);
    let shell = Region::rectangle([-2, -2], [500, 500]).unwrap();
    let inside_shell = unite(&shell, &baseline).unwrap();
    assert_eq!((inside_shell.edge_count(), inside_shell.walk_count()), (4, 1));

    let a = union_disks(&[disk(0, 0, 4)]).unwrap();
    let b = bulk(&[disk(4, 0, 4)]);
    let tangent = unite(&a, &b).unwrap();
    assert_eq!((tangent.point_count(), tangent.edge_count(), tangent.walk_count()), (131, 132, 66));
    assert_eq!(intersection_dimension(&a, &b).unwrap(), Dim::Point);

    let shell = Region::rectangle([-20, -20], [20, 20]).unwrap();
    let hole = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let ring = difference(&shell, &hole).unwrap();
    // 圆层达到快路规模。环加分离圆孔仍有原孔，外部不是所有边的右邻。
    let with_hole = unite(&ring, &baseline).unwrap();
    assert_eq!(with_hole.walk_count(), 66);
    assert_eq!((0..with_hole.component_count()).filter(|&id| with_hole.component(id).unwrap().kind == RegionComponentKind::Hole).count(), 1);
    let island = bulk(&[disk(0, 0, 5)]);
    let with_island = unite(&ring, &island).unwrap();
    assert_eq!(with_island.walk_count(), 67);
    assert_eq!((0..with_island.component_count()).filter(|&id| with_island.component(id).unwrap().kind == RegionComponentKind::Hole).count(), 1);
    let center = union_disks(&[disk(0, 0, 1)]).unwrap();
    assert_eq!(intersection_dimension(&with_island, &center).unwrap(), Dim::Area);
}
