use super::{selection::CheckedSelection, super::input::{Projection, project_edge}};
use crate::{PublishedRegion, PublishedRegionEdge, error::{observe, rejected, require}};
use crate::publication::pad_difference::LocalDomain;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::QuadraticInputLimbs;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::{ProjectionEdge, PublishedGeometryProjection};
use core::{mem::size_of, ptr};

#[derive(Clone, Copy)]
struct Edge {
    original: usize,
    points: [usize; 2],
}

/// 只存大侧保留的稳定号。点号去重保持同一发布顶点跨多个游走的共享。
pub(super) struct Directory<'a, 'l> {
    input: &'a PublishedRegion,
    ledger: &'l ResourceLedger,
    point_ids: BudgetedScratch<'l, usize>,
    unique_points: usize,
    edges: BudgetedScratch<'l, Edge>,
}

impl<'a, 'l> Directory<'a, 'l> {
    /// @brief 为已核对的完整游走建立只依赖保留边数的稠密点号。
    /// @pre 选择凭据借用实际调用的输入及完整排除证据。
    /// @complexity R 条保留边，O(R log(R+1)) 时间和 O(R) 计费槽。R 至多 64。
    pub(super) fn build(
        selection: &CheckedSelection<'l, 'a>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let input = selection.inputs()[selection.large()];
        Self::build_for(input, selection.ledger(), selection.walks(), selection.retained_edges(), cancel)
    }

    fn build_for(
        input: &'a PublishedRegion, ledger: &'l ResourceLedger, walks: &[usize], retained: usize,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        let mut point_ids = BudgetedScratch::try_allocate(ledger, retained)?;
        let mut edges = BudgetedScratch::try_allocate(ledger, retained)?;
        visit_walks(input, walks, cancel, |original, edge| {
            point_ids.push(edge.endpoints[0])?;
            edges.push(Edge { original, points: edge.endpoints })
        })?;
        // 闭游走的所有终点也必为保留起点。整数排序只接触有界局部号表。
        let ids = point_ids.as_mut_slice();
        ids.sort_unstable();
        let mut unique_points = 0;
        for i in 0..ids.len() {
            if unique_points == 0 || ids[unique_points - 1] != ids[i] {
                ids[unique_points] = ids[i];
                unique_points += 1;
            }
        }
        let ids = &ids[..unique_points];
        for edge in edges.as_mut_slice() {
            observe(cancel)?;
            let [start, end] = edge.points.map(|id| ids.binary_search(&id).map_err(|_| rejected()));
            edge.points = [start?, end?];
        }
        Ok(Self { input, ledger, point_ids, unique_points, edges })
    }

    /// @brief 对照实际原游走逐行核实原边号、原端点、稠密映射及原后继。
    /// @post 接续核对通过后才借出封闭绑定。点边投影、左右持有者和游走范围共用同一份来源。
    /// @complexity O(R) 时间和 O(1) 独立控制。位集合容纳最多 64 个局部点。
    pub(super) fn verify<'d>(
        &'d self, selection: &CheckedSelection<'d, 'a>, cancel: CancellationToken<'_>,
    ) -> Result<CheckedSources<'d, 'a>> {
        observe(cancel)?;
        let large = selection.large();
        let input = selection.inputs()[large];
        let local = self.verify_for(input, selection.ledger(), selection.walks(), selection.retained_edges(), cancel)?;
        let mut roles = selection.inputs().map(|input| Source { full: Projection { input }, local: None });
        roles[large].local = Some(local);
        Ok(CheckedSources { roles, ledger: self.ledger })
    }

    fn verify_for<'d>(
        &'d self, input: &PublishedRegion, ledger: &ResourceLedger, walks: &'d [usize],
        retained: usize, cancel: CancellationToken<'_>,
    ) -> Result<Local<'d>> {
        observe(cancel)?;
        require(ptr::eq(self.input, input) && ptr::eq(self.ledger, ledger)
            && self.edges.as_slice().len() == retained && walks.windows(2).all(|pair| pair[0] < pair[1]))?;
        let points = self.point_ids.as_slice().get(..self.unique_points).ok_or_else(rejected)?;
        require(points.len() <= 64 && points.windows(2).all(|pair| pair[0] < pair[1]))?;

        let mut rows = self.edges.as_slice().iter();
        let mut used = 0u64;
        for &walk_id in walks {
            observe(cancel)?;
            let walk = input.walk(walk_id).ok_or_else(rejected)?;
            let first = walk.edge(0).ok_or_else(rejected)?;
            for (position, original) in walk.edges().enumerate() {
                observe(cancel)?;
                let edge = input.edge(original).ok_or_else(rejected)?;
                let row = rows.next().ok_or_else(rejected)?;
                require(row.original == original && edge.walk == walk_id
                    && edge.successor == walk.edge(position + 1).unwrap_or(first))?;
                for (old, local) in edge.endpoints.into_iter().zip(row.points) {
                    require(points.get(local) == Some(&old))?;
                    used |= 1u64 << local;
                }
            }
        }
        require(rows.next().is_none() && used.count_ones() as usize == points.len())?;
        Ok(Local { points, edges: self.edges.as_slice(), walks })
    }
}

/// @brief 将已证局部差集的左右保留壳各投影一次，绑定原对象和调用账目。
/// @pre 完整选择证明由扣钻计划持有，各侧保留壳至多 32 个，且每壳恰两边。
/// @post 两侧均通过原边身份、端点和接续核验。调用方只能在该作用域内借用。
pub(in crate::region_boolean) fn with_difference_sources<T>(
    domain: &LocalDomain<'_, '_, '_>, cancel: CancellationToken<'_>,
    consume: impl FnOnce(&CheckedSources<'_, '_>) -> Result<T>,
) -> Result<T> {
    let ledger = domain.ledger();
    let [a, b] = domain.inputs();
    let [lhs, rhs] = domain.walks();
    require(!lhs.is_empty() && !rhs.is_empty() && lhs.len() <= 32 && rhs.len() <= 32)?;
    let [p, q] = [lhs.len() * 2, rhs.len() * 2];
    let da = Directory::build_for(a, ledger, lhs, p, cancel)?;
    let db = Directory::build_for(b, ledger, rhs, q, cancel)?;
    let [la, lb] = [da.verify_for(a, ledger, lhs, p, cancel)?, db.verify_for(b, ledger, rhs, q, cancel)?];
    let sources = CheckedSources {
        roles: [Source { full: Projection { input: a }, local: Some(la) },
            Source { full: Projection { input: b }, local: Some(lb) }],
        ledger,
    };
    consume(&sources)
}

fn visit_walks<'a>(
    input: &'a PublishedRegion, walks: &[usize], cancel: CancellationToken<'_>,
    mut consume: impl FnMut(usize, PublishedRegionEdge<'a>) -> Result<()>,
) -> Result<()> {
    for &id in walks {
        observe(cancel)?;
        for edge in input.walk(id).ok_or_else(rejected)?.edges() {
            observe(cancel)?;
            consume(edge, input.edge(edge).ok_or_else(rejected)?)?;
        }
    }
    Ok(())
}

/// 仅由目录核验生成。两侧持有者从实际投影读取，游走长度从该侧的实际冻结目录派生。
pub(in crate::region_boolean) struct CheckedSources<'s, 'a> {
    roles: [Source<'s, 'a>; 2],
    ledger: &'s ResourceLedger,
}

impl<'a> CheckedSources<'_, 'a> {
    pub(in crate::region_boolean) fn matches_ledger(&self, ledger: &ResourceLedger) -> bool {
        ptr::eq(self.ledger, ledger)
    }

    pub(in crate::region_boolean) fn inputs(&self) -> [&'a PublishedRegion; 2] {
        self.roles.each_ref().map(|source| source.full.input)
    }

    pub(in crate::region_boolean) fn projections(&self) -> &[impl PublishedGeometryProjection; 2] {
        &self.roles
    }

    pub(in crate::region_boolean) fn walk_counts(&self) -> [usize; 2] {
        self.roles.each_ref().map(|source| match &source.local {
            Some(local) => local.walks.len(),
            None => source.full.input.walk_count(),
        })
    }

    pub(in crate::region_boolean) fn walk_len(&self, role: usize, index: usize) -> Result<usize> {
        let source = self.roles.get(role).ok_or_else(rejected)?;
        let original = match &source.local {
            Some(local) => *local.walks.get(index).ok_or_else(rejected)?,
            None => index,
        };
        let walk = source.full.input.walk(original).ok_or_else(rejected)?;
        require(walk.edge_count() != 0)?;
        Ok(walk.edge_count())
    }
}

struct Source<'s, 'a> {
    full: Projection<'a>,
    local: Option<Local<'s>>,
}

struct Local<'s> {
    points: &'s [usize],
    edges: &'s [Edge],
    walks: &'s [usize],
}

impl PublishedGeometryProjection for Source<'_, '_> {
    fn point_count(&self) -> usize {
        self.local.as_ref().map_or_else(|| self.full.point_count(), |local| local.points.len())
    }

    fn edge_count(&self) -> usize {
        self.local.as_ref().map_or_else(|| self.full.edge_count(), |local| local.edges.len())
    }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        observe(cancel)?;
        let original = match &self.local {
            Some(local) => *local.points.get(index).ok_or_else(rejected)?,
            None => index,
        };
        self.full.point_limbs(original, cancel)
    }

    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, mut visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        if let Some(local) = &self.local {
            for row in local.edges {
                observe(cancel)?;
                let edge = self.full.input.edge(row.original).ok_or_else(rejected)?;
                visit(project_edge(&edge, row.points))?;
            }
            Ok(())
        } else {
            self.full.visit_edges(cancel, visit)
        }
    }
}

/// 号表、验证和借用投影的固定控制。通用精确投影及排列已单独计费。
pub(super) fn control_bytes() -> usize {
    size_of::<(
        [Directory<'_, '_>; 3], [Result<Directory<'_, '_>>; 2],
        [CheckedSources<'_, '_>; 3], [Result<CheckedSources<'_, '_>>; 2],
        [BudgetedScratch<'_, usize>; 3], [BudgetedScratch<'_, Edge>; 3],
        [crate::PublishedRegionWalk<'_>; 4], [crate::PublishedRegionEdge<'_>; 5],
        [Result<ProjectionEdge<'_>>; 3], [Result<[QuadraticInputLimbs<'_>; 2]>; 3],
        [Edge; 4], [&[usize]; 5], [&[Edge]; 3], [usize; 32], [u64; 12], [CancellationToken<'_>; 7],
    )>()
}

pub(in crate::region_boolean) fn difference_control_bytes() -> u64 {
    (2 * control_bytes() + size_of::<(
        [LocalDomain<'_, '_, '_>; 4], [Local<'_>; 4], [CheckedSources<'_, '_>; 3],
        [&'static [usize]; 6], [usize; 16], [CancellationToken<'_>; 6],
    )>()) as u64
}
