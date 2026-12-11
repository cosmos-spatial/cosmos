use super::{ordinary::curves::{SelectedEdge, selection_control_bytes, with_selected_curves}, payload::PreparedContacts};
use crate::{
    CheckedArrangementRegion, CheckedEventEmbedding, PreparedSupport, PublishedOrdinarySupportIntersection,
    contour_support_control_bytes,
    error::{observe, overflow, rejected, require},
    projection_control_bytes, publish::{disjoint_curve_control_bytes, prepare_disjoint_selected_curves},
    support_intersection::regular::prepare_selected,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, ContourClosure, EventMerge, MaterialMember::Inside};
use cosmos_runtime::{BudgetedScratch, ResourceLedger, two_shared_results_control_cost};
use core::{mem::size_of, ptr};

mod points;

type Material<'a> = ArrangementMaterial<'a, 'a, 'a, 'a, 'a, 'a>;

struct ClipTruth<'a, 'c> {
    material: &'a Material<'a>,
    split: usize,
    cancel: CancellationToken<'c>,
}

#[derive(Clone, Copy)]
struct Atom {
    wire: bool,
    material: bool,
}

/// 线面普通交实际冻结且分别核对的两个载荷，仍以本次账目持有。
#[must_use]
pub struct PreparedWireRegionIntersection<'l> {
    curves: PreparedSupport<'l>,
    points: PreparedContacts<'l>,
}

impl PreparedWireRegionIntersection<'_> {
    /// 全部暂存归还后，观察最终取消并一次移交两个实际载荷。
    pub fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedOrdinarySupportIntersection> {
        self.points.finish_with_curves(self.curves, cancel)
    }
}

/// 本阶段的固定执行控制。混合输入、全排列及材料控制由调用方另计。
pub fn wire_region_output_control_bytes() -> Result<u64> {
    let control = size_of::<(
        [ClipTruth<'_, '_>; 4], [Result<PreparedWireRegionIntersection<'_>>; 4],
        [Result<PreparedSupport<'_>>; 4], [Result<PublishedOrdinarySupportIntersection>; 3],
        [BudgetedScratch<'_, Atom>; 4], [&[Atom]; 4],
        [Result<usize>; 8], [usize; 24], [CancellationToken<'_>; 6],
        [&ResourceLedger; 8], [Result<()>; 8],
    )>();
    [contour_support_control_bytes()?, two_shared_results_control_cost::<u32>()?,
        (control + points::control_bytes() + projection_control_bytes() + selection_control_bytes()
            + disjoint_curve_control_bytes()) as u64]
        .into_iter().try_fold(0u64, |sum, value| sum.checked_add(value).ok_or_else(overflow))
}

/// @brief 由已检混合嵌入和实际 B 材料派生一维正则交或差。
/// @pre 前 split 个开放单片段是发布 A 的规范边，其余均为发布 B 的材料在左闭走向。
/// 材料凭据须与同批事件及该归属绑定。输入、执行控制和暂存归入同一次账目。
/// @post 保留 A 中属于闭材料（交）或两侧皆外（差）的开边的闭包，可继续精确运算。
/// outside 为真取差。仅一个已核冻结曲线载荷，每条派生原子边是一个开放来源。
/// @complexity V 为事件点，E 为原子边，J 为来源，S 为子边，M 为所选开边数。
/// 选取和核验访问 O(V+E+J+S)。无共端曲边直接冻结，圆键排序按实际弧数计。
/// 有共端时仅规范化 M 条已核选边及其实际端点。
/// @thread_safety 只借已检事件及材料，调用独占账目及暂存。
pub fn prepare_wire_region_curves<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    material: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    split: usize, carrier_bits: u64, outside: bool,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedSupport<'l>> {
    let truth = ClipTruth::new(checked, material.material(), split, cancel)?;
    let atoms = truth.classify(ledger)?;
    truth.prepare_curves(checked, atoms.as_slice(), carrier_bits, outside, ledger)
}

/// @brief 在一次已检混合嵌入上准备线面普通交的共曲段和额外孤立点。
/// @pre 沿用 prepare_wire_region_curves 的同批双角色、精确输入和计量合同。
/// @post 孤立点有 A 入射且贴邻 B 内部扇区，无入射共曲段。按精确坐标去重、排序。
/// @complexity 曲段同正则交，孤立点追加 O(V+E+J+W) 时间和 O(V) 标记槽，
/// W 为点载荷幅值与目录字数。每条原子弧只产生常数个子边。
/// @thread_safety 两载荷同账绑定。调用释放所有暂存后消费待发布组合。
pub fn prepare_wire_region_intersection<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    material: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    split: usize, carrier_bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedWireRegionIntersection<'l>> {
    let truth = ClipTruth::new(checked, material.material(), split, cancel)?;
    let atoms = truth.classify(ledger)?;
    let points = points::prepare(&truth, atoms.as_slice(), ledger)?;
    let curves = truth.prepare_curves(checked, atoms.as_slice(), carrier_bits, false, ledger)?;
    Ok(PreparedWireRegionIntersection { curves, points })
}

impl<'a, 'c> ClipTruth<'a, 'c> {
    fn new(
        checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        material: &'a Material<'a>, split: usize, cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        let truth = Self { material, split, cancel };
        let events = truth.events();
        let rows = events.original_contours();
        let owners = material.contour_owners();
        require(ptr::eq(events, checked.events()) && rows.len() == owners.len() && split <= rows.len()
            && material.input_count() == 2 && material.input() == Some(1))?;
        for (index, (contour, &owner)) in rows.iter().zip(owners).enumerate() {
            observe(cancel)?;
            if index < split {
                require(owner == 0 && contour.closure == ContourClosure::Open && contour.fragments.len() == 1)?;
                let source = events.source(index).ok_or_else(rejected)?;
                require(source.contour() == index && source.fragment_index() == 0)?;
            } else {
                require(owner == 1 && contour.closure == ContourClosure::Closed)?;
            }
        }
        Ok(truth)
    }

    fn events(&self) -> &EventMerge<'a, 'a, 'a, 'a, 'a> {
        self.material.faces().components().rotation().events()
    }

    fn classify<'l>(&self, ledger: &'l ResourceLedger) -> Result<BudgetedScratch<'l, Atom>> {
        let events = self.events();
        let skeleton = self.material.faces().components();
        let mut result = BudgetedScratch::try_allocate(ledger, events.edge_count())?;
        for index in 0..events.edge_count() {
            observe(self.cancel)?;
            let mut wire = false;
            for (source, _) in events.edge_sources(index).ok_or_else(rejected)? {
                observe(self.cancel)?;
                wire |= source < self.split;
            }
            let mut subedges = skeleton.subedges(index).ok_or_else(rejected)?;
            let first = subedges.next().ok_or_else(rejected)?;
            let sides = self.material.half_edge_members(2 * first).ok_or_else(rejected)?;
            for child in subedges {
                observe(self.cancel)?;
                // 极值细分沿原子正向延伸，中间无真实交会，材料左右位不变。
                require(self.material.half_edge_members(2 * child) == Some(sides))?;
            }
            result.push(Atom { wire, material: sides.contains(&Inside) })?;
        }
        Ok(result)
    }

    fn wire_source(&self, atom: usize) -> Result<bool> {
        let events = self.events();
        for (source, _) in events.edge_sources(atom).ok_or_else(rejected)? {
            observe(self.cancel)?;
            let row = events.source(source).ok_or_else(rejected)?.contour();
            if self.material.contour_owners().get(row) == Some(&0) { return Ok(true); }
        }
        Ok(false)
    }

    fn material_sector(&self, half: usize) -> Result<bool> {
        let [left, right] = self.material.faces().half_edge_faces(half).ok_or_else(rejected)?;
        Ok(self.material.member(left) == Some(Inside) || self.material.member(right) == Some(Inside))
    }

    // 核验按轮廓归属及实际面编号读取权威材料，独立于编码前的选中标记。
    fn expected(&self, atom: usize, outside: bool) -> Result<bool> {
        if !self.wire_source(atom)? { return Ok(false); }
        let first = self.material.faces().components().subedges(atom).ok_or_else(rejected)?
            .next().ok_or_else(rejected)?;
        Ok(self.material_sector(2 * first)? != outside)
    }

    fn prepare_curves<'l>(
        &self, checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        atoms: &[Atom], carrier_bits: u64, outside: bool, ledger: &'l ResourceLedger,
    ) -> Result<PreparedSupport<'l>> {
        let keep = |index: usize| {
            let atom = atoms.get(index).ok_or_else(rejected)?;
            Ok(atom.wire && atom.material != outside)
        };
        if let Some(result) = prepare_disjoint_selected_curves(
            checked, carrier_bits, ledger, self.cancel, keep, |atom| self.expected(atom, outside), |_| Ok(()),
        )? {
            return Ok(result);
        }
        // 独立核验实际投影边目录，再由同一派生轮廓核对规范支撑的冻结件。
        with_selected_curves(self.events(), ledger, self.cancel, |emit| {
            for atom in 0..atoms.len() {
                observe(self.cancel)?;
                if keep(atom)? { emit(atom)?; }
            }
            Ok(())
        }, |edges, point_ids| self.verify_projection(edges, point_ids, outside), |fragments, bits| {
            prepare_selected(fragments, bits, ledger, self.cancel, |actual| {
                require(actual.len() == fragments.len())?;
                for (contour, fragment) in actual.iter().zip(fragments) {
                    observe(self.cancel)?;
                    require(contour.closure == ContourClosure::Open
                        && ptr::eq(contour.fragments, core::slice::from_ref(fragment)))?;
                }
                Ok(())
            })
        })
    }

    fn verify_projection(&self, edges: &[SelectedEdge], point_ids: &[usize], outside: bool) -> Result<()> {
        let events = self.events();
        let mut selected = edges.iter();
        for atom in 0..events.edge_count() {
            observe(self.cancel)?;
            if !self.expected(atom, outside)? { continue; }
            let row = selected.next().ok_or_else(rejected)?;
            require(row.edge == atom)?;
            let [start, end] = row.endpoints.map(|id| point_ids.get(id).copied());
            let edge = events.edge(atom).ok_or_else(rejected)?;
            require([start, end] == edge.endpoints().map(Some))?;
        }
        require(selected.next().is_none())
    }
}
