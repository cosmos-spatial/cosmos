use super::Numbering;
use cosmos_region_boundary::RegionComponentKind::{self, Interior};

fn assert_bijection(
    count: usize,
    source: impl Fn(usize) -> Option<usize>,
    stable: impl Fn(usize) -> Option<usize>,
) -> bool {
    for id in 0..count {
        assert_eq!(stable(source(id).unwrap()), Some(id));
        assert_eq!(source(stable(id).unwrap()), Some(id));
    }
    assert_eq!(stable(count), None);
    assert_eq!(source(usize::MAX), None);
    (0..count).any(|id| source(id) != Some(id))
}

pub(super) fn assert_maps(view: &Numbering<'_>) -> bool {
    let points = assert_bijection(view.point_count(), |p| view.source_point(p), |p| view.stable_point(p));
    let edges = assert_bijection(view.edge_count(), |e| view.source_edge(e), |e| view.stable_edge(e));
    let walks = assert_bijection(view.walk_count(), |w| view.source_walk(w), |w| view.stable_walk(w));
    let components = assert_bijection(view.component_count(), |c| view.source_component(c), |c| view.stable_component(c));
    points || edges || walks || components
}

/// 从手列的几何与关联表独立检查稳定编号。逐边右侧由期望的补集成员表取得。
pub(super) fn assert_topology(
    view: &Numbering<'_>,
    endpoints: &[[usize; 2]],
    walks: &[(usize, &[usize])],
    components: &[(RegionComponentKind, &[usize])],
) {
    assert_eq!(view.edge_count(), endpoints.len());
    assert_eq!(view.walk_count(), walks.len());
    assert_eq!(view.component_count(), components.len());
    assert!(view.point(view.point_count()).is_none());
    assert!(view.edge(view.edge_count()).is_none());
    assert!(view.edge_key(view.edge_count()).is_none());
    assert!(view.walk(view.walk_count()).is_none());
    assert!(view.component(view.component_count()).is_none());
    assert_eq!(view.walk_edge(view.walk_count(), 0), None);
    assert_eq!(view.component_member(view.component_count(), 0), None);

    let mut visited = vec![false; endpoints.len()];
    for (id, &(left, edges)) in walks.iter().enumerate() {
        let walk = view.walk(id).unwrap();
        assert_eq!(walk.left_component, left);
        assert_eq!(walk.edge_count, edges.len());
        assert_eq!(view.walk_edge(id, edges.len()), None);
        for (position, &edge) in edges.iter().enumerate() {
            assert!(!visited[edge]);
            visited[edge] = true;
            assert_eq!(view.walk_edge(id, position), Some(edge));
            let record = view.edge(edge).unwrap();
            let successor = edges[(position + 1) % edges.len()];
            assert_eq!(record.endpoints, endpoints[edge]);
            assert_eq!(record.walk, id);
            assert_eq!(record.successor, successor);
            assert_eq!(record.endpoints[1], view.edge(successor).unwrap().endpoints[0]);
            assert_eq!(record.left_component, left);
            let right = components.iter().position(|&(kind, members)| kind != Interior && members.contains(&edge));
            assert_eq!(Some(record.right_component), right);
        }
    }
    assert!(visited.into_iter().all(|seen| seen));
    for (id, &(kind, members)) in components.iter().enumerate() {
        let component = view.component(id).unwrap();
        assert_eq!(component.kind, kind);
        assert_eq!(component.member_count, members.len());
        for (position, &member) in members.iter().enumerate() {
            assert_eq!(view.component_member(id, position), Some(member));
        }
        assert_eq!(view.component_member(id, members.len()), None);
    }
}
