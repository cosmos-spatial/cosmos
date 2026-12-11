use super::{circle::Circle, kind::{Effect, Relation, ShellKind}, slots::{MISSING, filled},
    super::{PublishedRegionGeometry, payload::Payload}};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Interior};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Shell {
    pub(super) edges: [usize; 2],
    pub(super) bounds: [[i64; 2]; 2],
    kind: ShellKind,
    circles: [Circle; 2],
}

impl Shell {
    /// @brief 从不超过四个受检闭盘对推导实际壳的严格关系。
    /// @pre 右为整圆或两盘并壳。两个壳都已与各自的真实弧向和交点绑定。
    /// 并壳内的各右支撑盘允许分别由不同左支撑盘严格包含。交壳包含要求每个右支撑
    /// 都在所有左支撑内。只有支撑盘关系推出整个真实壳的关系才可直接改拓扑。
    pub(super) fn effect(&self, drill: &Self) -> Result<Effect> {
        let a = self.supports();
        let b = drill.supports();
        if a.len() == 1 && b.len() == 1 {
            return Ok(match a[0].relation(b[0])? {
                Some(Relation::Separate) => Effect::Separate,
                Some(Relation::LeftContains) => Effect::Hole,
                Some(Relation::RightContains) => Effect::Delete,
                Some(Relation::Contact) => Effect::Contact,
                Some(Relation::Crossing) | None => Effect::Unresolved,
            });
        }
        let mut pairs = [[None; 2]; 2];
        for (i, lhs) in a.iter().enumerate() {
            for (j, rhs) in b.iter().enumerate() { pairs[i][j] = lhs.relation(*rhs)?; }
        }
        let intersection = self.kind == ShellKind::TwoDiskIntersection;
        let hole = (0..b.len()).all(|j| {
            let inside = |i: usize| pairs[i][j] == Some(Relation::LeftContains);
            if intersection { (0..a.len()).all(inside) } else { (0..a.len()).any(inside) }
        });
        if hole { return Ok(Effect::Hole); }
        let covered = |i: usize| pairs[i][..b.len()].contains(&Some(Relation::RightContains));
        let separate = |i: usize| pairs[i][..b.len()].iter().all(|&v| v == Some(Relation::Separate));
        let all_left = |f: &dyn Fn(usize) -> bool| {
            if intersection { (0..a.len()).any(f) } else { (0..a.len()).all(f) }
        };
        if all_left(&covered) { return Ok(Effect::Delete); }
        if all_left(&separate) { return Ok(Effect::Separate); }
        if pairs.iter().flatten().any(|&v| v == Some(Relation::Contact)) { return Ok(Effect::Contact); }
        Ok(Effect::Unresolved)
    }

    pub(super) fn is_disk(&self) -> bool { self.kind == ShellKind::Disk }
    pub(super) fn is_union(&self) -> bool { self.kind == ShellKind::TwoDiskUnion }

    pub(super) fn supports(&self) -> &[Circle] {
        if self.is_disk() { &self.circles[..1] } else { &self.circles }
    }
}

/// 原闭边界的证据目录。点只能属于一条壳，拒绝同侧点接触。
pub(super) struct Shells<'l> {
    pub(super) shells: BudgetedScratch<'l, Shell>,
    pub(super) point_walks: BudgetedScratch<'l, usize>,
}

impl<'l> Shells<'l> {
    pub(super) fn admits(source: &Payload<'_>) -> bool {
        let s = source.shape;
        s.walks != 0 && s.components.checked_sub(1) == Some(s.walks)
            && s.walks.checked_mul(2) == Some(s.edges) && s.points == s.edges
    }

    /// @brief 从冻结实际输入证明壳无孔、简单、互不接触且每壳恰由两条弧组成。
    /// 已发布区域的规范边界不相交，除了共用规范点。仅一个游走、右为外部和
    /// 全局端点单壳归属排除内孔、嵌套及共点。两边必须互为后继且端点互换。
    /// @complexity 对 N 个输入点、边和游走 O(N) 存储和定宽几何操作。
    pub(super) fn read(
        source: &Payload<'_>, right: bool, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self>> {
        let s = source.shape;
        source.verify_directory()?;
        let exterior = source.component(0)?;
        require(exterior.kind == Exterior)?;
        if exterior.member_count() != s.edges { return Ok(None); }
        let mut shells = BudgetedScratch::try_allocate(ledger, s.walks)?;
        let mut point_walks = filled(ledger, s.points, MISSING, cancel)?;
        for walk in 0..s.walks {
            observe(cancel)?;
            let Some((shell, points)) = read_shell(source, walk, right)? else { return Ok(None); };
            for p in points {
                let slot = point_walks.as_mut_slice().get_mut(p).ok_or_else(rejected)?;
                if *slot != MISSING { return Ok(None); }
                *slot = walk;
            }
            shells.push(shell)?;
        }
        // 两个不同点乘壳数已经等于完整点数。逐点占槽与范围检查同时保证无漏点。
        Ok(Some(Self { shells, point_walks }))
    }

    pub(super) fn len(&self) -> usize { self.shells.as_slice().len() }
    pub(super) fn get(&self, id: usize) -> Result<&Shell> { self.shells.as_slice().get(id).ok_or_else(rejected) }
}

fn read_shell(source: &Payload<'_>, id: usize, right: bool) -> Result<Option<(Shell, [usize; 2])>> {
    let walk = source.walk(id)?;
    let material = source.component(walk.left_component)?;
    if walk.edge_count() != 2 || material.kind != Interior || material.member_count() != 1
        || material.member(0) != Some(id) {
        return Ok(None);
    }
    let edge_id = |i| walk.edge(i).ok_or_else(rejected);
    let edges = [edge_id(0)?, edge_id(1)?];
    let [a, b] = [source.edge(edges[0])?, source.edge(edges[1])?];
    for (edge, next) in [(&a, edges[1]), (&b, edges[0])] {
        require(edge.walk == id && edge.left_component == walk.left_component && edge.successor == next)?;
        if edge.right_component != 0 || !matches!(edge.geometry, PublishedRegionGeometry::Arc { direction: Counterclockwise, .. }) {
            return Ok(None);
        }
    }
    let [p, q] = a.endpoints;
    require(p != q && b.endpoints == [q, p] && edges[0] < edges[1])?;
    let [Some(a), Some(b)] = [Circle::read(a.geometry), Circle::read(b.geometry)] else { return Ok(None); };
    let kind = if a == b {
        // 相异起点互换且方向相同，两条规范圆弧完整覆盖同一载体。
        ShellKind::Disk
    } else {
        // 已发布来源保证两端都在两圆上。真交点有两个，开弧沿另一圆内或外恒定。
        match (a.arc_exterior(b, p < q), b.arc_exterior(a, q < p)) {
            (Some(true), Some(true)) => ShellKind::TwoDiskUnion,
            (Some(false), Some(false)) if !right => ShellKind::TwoDiskIntersection,
            _ => return Ok(None),
        }
    };
    let (Some(a_bounds), Some(b_bounds)) = (a.bounds(), b.bounds()) else { return Ok(None); };
    let bounds = core::array::from_fn(|i| [a_bounds[i][0].min(b_bounds[i][0]), a_bounds[i][1].max(b_bounds[i][1])]);
    Ok(Some((Shell { edges, bounds, kind, circles: [a, b] }, [p, q])))
}
