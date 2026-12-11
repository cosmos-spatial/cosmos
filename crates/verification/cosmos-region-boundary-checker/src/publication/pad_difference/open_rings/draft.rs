use super::qualification::Cut;
use crate::{
    error::{capacity_error, observe, rejected, require},
    publication::{
        PublishedRegionEdge, PublishedRegionGeometry, RegionPoint, RegionRational,
        encode::Writer, numbers::Record, payload::Payload, separate::compare::{Keys, terms, width}, shape::Shape,
    },
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection::{Clockwise, Counterclockwise}, CircleCrossingCapacity,
    FragmentIntersectionPoint, RationalCircleInput, ordered_circle_crossings};
use cosmos_numeric::RationalRef;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Roots<'l> {
    words: BudgetedScratch<'l, u32>,
    groups: BudgetedScratch<'l, [usize; 2]>,
}

impl Roots<'_> {
    fn payload(&self, group: usize) -> Result<Payload<'_>> {
        let &[start, end] = self.groups.as_slice().get(group).ok_or_else(rejected)?;
        let words = self.words.as_slice().get(start..end).ok_or_else(rejected)?;
        Ok(Payload { shape: Shape::points_only(2), words })
    }
}

/// 内端点借实物右并壳，外端点仅占本次受控根记录，边号按闭游走局部次序布置。
pub(super) struct Draft<'s, 'a, 'l> {
    pub(super) sources: &'s [Payload<'a>; 2],
    pub(super) cuts: &'s [Cut],
    roots: Roots<'l>,
}

impl<'s, 'a, 'l> Draft<'s, 'a, 'l> {
    /// @brief 用原圆的实际位宽规划根轴、重借和根输出，生产 O+、O−。
    /// @complexity K 个切口各一次多字求交，另用一份公共暂存和 K 组实际点记录。
    pub(super) fn build(
        sources: &'s [Payload<'a>; 2], cuts: &'s [Cut], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut bits = 1;
        for &cut in cuts {
            observe(cancel)?;
            for edge in source_edges(sources, cut)? {
                for r in terms(edge.geometry) { bits = bits.max(width(r)); }
            }
        }
        let mut keys = Keys::for_arcs(bits, ledger, cancel)?;
        let plan = CircleCrossingCapacity::new(bits, None)?;
        let mut work = BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?;
        let mut output = BudgetedScratch::try_allocate_filled(ledger, plan.output_layout().capacity(), 0, cancel)?;
        // 两个根的八个有理值只借求交输出区的独占幅值槽。
        // 每组最多再写四个坐标标签、八组有理词头和两个目录偏移。
        let per_cut = output.as_slice().len().checked_add(4 + 8 * 3 + 2).ok_or_else(capacity_error)?;
        let total = per_cut.checked_mul(cuts.len()).ok_or_else(capacity_error)?;
        let mut roots = Roots {
            words: BudgetedScratch::try_allocate_filled(ledger, total, 0, cancel)?,
            groups: BudgetedScratch::try_allocate(ledger, cuts.len())?,
        };
        let mut next = 0usize;
        for &cut in cuts {
            observe(cancel)?;
            let [p, _, d1] = source_edges(sources, cut)?;
            let p = keys.rationals(terms(p.geometry))?;
            let d1 = keys.rationals(terms(d1.geometry))?;
            let pair = ordered_circle_crossings(
                [circle(&p), circle(&d1)],
                work.as_mut_slice(), output.as_mut_slice(), &plan, cancel,
            )?;
            let encode = |words| {
                let mut writer = Writer::new(words, 2, cancel);
                for i in 0..2 {
                    writer.begin_record()?;
                    writer.point(FragmentIntersectionPoint::Constructed(pair.get(i).ok_or_else(rejected)?))?;
                }
                let (_, count) = writer.finish()?;
                Ok::<_, cosmos_foundation::Error>(count)
            };
            let count = encode(None)?;
            require(count <= per_cut)?;
            let end = next.checked_add(count).ok_or_else(capacity_error)?;
            let words = roots.words.as_mut_slice().get_mut(next..end).ok_or_else(rejected)?;
            require(encode(Some(words))? == count)?;
            roots.groups.push([next, end])?;
            next = end;
        }
        Ok(Self { sources, cuts, roots })
    }

    pub(super) fn raw_point(&self, local: usize) -> Result<&[u32]> {
        let group = local / 4;
        let vertex = local % 4;
        if vertex < 2 {
            return self.roots.payload(group)?.raw_record(vertex);
        }
        let cut = *self.cuts.get(group).ok_or_else(rejected)?;
        let inner = self.sources[1].edge(cut.drills[0])?;
        // D0 原有外露 CCW 弧从 I+ 到 I−，反向后 I− 先于 I+。
        self.sources[1].raw_record(inner.endpoints[3 - vertex])
    }

    pub(super) fn point(&self, local: usize) -> Result<RegionPoint<'_>> {
        let mut record = Record::new(self.raw_point(local)?);
        let point = record.point()?;
        record.finish()?;
        Ok(point)
    }

    pub(super) fn edge(&self, id: usize) -> Result<PublishedRegionEdge<'a>> {
        let group = id / 4;
        let slot = id % 4;
        let cut = *self.cuts.get(group).ok_or_else(rejected)?;
        let [p, d0, d1] = source_edges(self.sources, cut)?;
        let [h, k, radius_squared] = terms([&p, &d1, &d0, &d1][slot].geometry);
        let direction = if slot == 0 { Counterclockwise } else { Clockwise };
        let successor = 4 * group + (slot + 1) % 4;
        Ok(PublishedRegionEdge { geometry: PublishedRegionGeometry::Arc { h, k, radius_squared, direction },
            endpoints: [id, successor], walk: group, successor, left_component: group + 1, right_component: 0 })
    }

    pub(super) fn widths(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        let mut bits = 1;
        for id in 0..self.cuts.len() * 4 {
            observe(cancel)?;
            for term in terms(self.edge(id)?.geometry).into_iter().chain(
                self.point(id)?.0.into_iter().flat_map(|q| [Some(q.center()), q.radical().map(|(_, r)| r)].into_iter().flatten())
            ) {
                bits = bits.max(width(term));
            }
        }
        Ok(bits)
    }
}

fn circle<'r, 'a>([h, k, radius_squared]: &'r [RationalRef<'a, 'a>; 3]) -> RationalCircleInput<'r, 'a, 'a> {
    RationalCircleInput { h, k, radius_squared }
}

pub(super) fn source_edges<'a>(sources: &[Payload<'a>; 2], cut: Cut) -> Result<[PublishedRegionEdge<'a>; 3]> {
    Ok([sources[0].edge(cut.pad)?, sources[1].edge(cut.drills[0])?, sources[1].edge(cut.drills[1])?])
}

pub(super) fn write_rats(writer: &mut Writer<'_, '_>, values: [RegionRational<'_>; 3]) -> Result<()> {
    for v in values { writer.raw_rational(v.sign(), v.numerator_limbs(), v.denominator_limbs())?; }
    Ok(())
}
