use super::{
    super::encode::Writer, geometry::{Dyadic, anchor_terms, carrier}, matching::Matching,
    number::{WidePoint, circle, read_circle, write_rat},
};
use crate::{Disk, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CircleAxisWidths, CircleCrossingCapacity, QuadraticInputLimbs, ordered_circle_crossings};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 仅保存已核匹配内的两圆交点。分离单圆与包含组的锚点由保留圆直接读取。
pub(super) struct Draft<'a, 'l> {
    input: &'a [Disk],
    sources: &'a [[usize; 2]],
    cuts: BudgetedScratch<'l, [WidePoint; 2]>,
    cut_slots: BudgetedScratch<'l, usize>,
}

impl<'a, 'l> Draft<'a, 'l> {
    /// @brief 为每个真穿越组用共享根轴内核构造两个解析边切换点。
    /// @post 交点顺序为有向圆心连线的左、右。存储只保留实际点的规范多字分量。
    /// @complexity G 个匹配组、K 个穿越组。一次 O(G) 扫描、K 次精确圆交，
    /// O(G+K) 记录和一份共用的定域多字工作区。
    pub(super) fn new(
        input: &'a [Disk], matching: &'a Matching<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let sources = matching.groups();
        let mut widths = CircleAxisWidths::default();
        let mut bits = 1;
        let mut count = 0;
        let mut rational = [0u32; 12];
        for &[a, b] in sources {
            observe(cancel)?;
            if a == b { continue; }
            count += 1;
            for index in [a, b] {
                let coefficients = carrier(input[index]);
                let source = read_circle(&coefficients, &mut rational, cancel)?;
                bits = bits.max(widths.include(circle(&source)));
            }
        }
        let mut draft = Self {
            input, sources,
            cuts: BudgetedScratch::try_allocate(ledger, count)?,
            cut_slots: BudgetedScratch::try_allocate(ledger, if count == 0 { 0 } else { sources.len() })?,
        };
        if count == 0 {
            return Ok(draft);
        }
        let plan = CircleCrossingCapacity::new(bits, widths.bound())?;
        let mut workspace = BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?;
        let mut output = BudgetedScratch::try_allocate_filled(ledger, plan.output_layout().capacity(), 0, cancel)?;
        for &[a, b] in sources {
            observe(cancel)?;
            if a == b {
                draft.cut_slots.push(usize::MAX)?;
                continue;
            }
            let [first, second] = [input[a], input[b]].map(carrier);
            let first = read_circle(&first, &mut rational, cancel)?;
            let second = read_circle(&second, &mut rational, cancel)?;
            let exact = ordered_circle_crossings([circle(&first), circle(&second)], workspace.as_mut_slice(),
                output.as_mut_slice(), &plan, cancel)?;
            let [left, right] = [0, 1].map(|side| exact.get(side).ok_or_else(rejected));
            let pair = [WidePoint::copy_from(left?, cancel)?, WidePoint::copy_from(right?, cancel)?];
            draft.cut_slots.push(draft.cuts.as_slice().len())?;
            draft.cuts.push(pair)?;
        }
        require(draft.cuts.as_slice().len() == count)?;
        Ok(draft)
    }

    pub(super) fn point(&self, id: usize) -> Result<Vertex<'_>> {
        let group = id / 2;
        let side = id % 2;
        let [a, b] = *self.sources.get(group).ok_or_else(rejected)?;
        if a == b {
            return Ok(Vertex::Anchor(anchor_terms(self.input[a], side)));
        }
        let slot = *self.cut_slots.as_slice().get(group).ok_or_else(rejected)?;
        let points = self.cuts.as_slice().get(slot).ok_or_else(rejected)?;
        Ok(Vertex::Cut(&points[side]))
    }

    pub(super) fn carrier(&self, edge: usize) -> Result<Disk> {
        let pair = self.sources.get(edge / 2).ok_or_else(rejected)?;
        self.input.get(pair[edge % 2]).copied().ok_or_else(rejected)
    }
}

pub(super) enum Vertex<'a> {
    Anchor([Dyadic; 2]),
    Cut(&'a WidePoint),
}

impl Vertex<'_> {
    pub(super) fn terms(&self) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        Ok(match self {
            Self::Anchor(terms) => terms.each_ref().map(Dyadic::axis),
            Self::Cut(point) => point.point()?.0.map(QuadraticInputLimbs::from),
        })
    }

    pub(super) fn write(&self, writer: &mut Writer<'_, '_>) -> Result<()> {
        match self {
            Self::Cut(point) => point.write(writer),
            Self::Anchor(terms) => {
                for term in terms {
                    writer.word(0)?;
                    write_rat(writer, term.limbs())?;
                }
                Ok(())
            }
        }
    }
}
