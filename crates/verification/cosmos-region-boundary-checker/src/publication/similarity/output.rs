use super::{
    atoms::Atoms, circles::Circles, draft::CheckedImage, edges::Edges, incidence::Incidence, points::Points,
    super::{PreparedRegion, encode::Writer, payload::Payload, separate::compare::Keys, shape::Shape},
};
use crate::error::{cancel_at, observe, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 绑定同一已检源像和共同细分的目标候选。布局持有者仅在同步调用中使用。
pub(super) struct Candidate<'a, 'd, 'b> {
    pub(super) image: &'a CheckedImage<'a>,
    pub(super) circles: &'a Circles<'d>,
    pub(super) points: &'a Points<'d, 'b>,
    pub(super) atoms: &'a Atoms<'d>,
    pub(super) edges: &'a Edges<'d>,
    pub(super) incidence: &'a Incidence<'d>,
}

impl Candidate<'_, '_, '_> {
    /// 真实字数定容，实际冻结载荷逐项读取见证所约束的点、边、游走和分量。
    /// 准备共享控制前完成本载荷的语义核验。返回只持该载荷，见证可以释放。
    pub(super) fn prepare<'l>(
        &self, keys: &mut Keys<'_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
        before_freeze: impl FnOnce(&mut [u32]),
    ) -> Result<PreparedRegion<'l>> {
        let shape = Shape::from_counts(self.points.kept().len(), self.edges.len(),
            self.incidence.walks().len(), self.incidence.component_count())?;
        let build = cancel_at(ErrorStage::CandidateConstruction);
        let words = self.write(shape, None, cancel).map_err(build)?;
        let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
        {
            let mut loan = owner.loan();
            loan.fill_to(words, 0, cancel).map_err(build)?;
            let output = loan.as_mut_slice();
            require(self.write(shape, Some(output), cancel).map_err(build)? == words)?;
            before_freeze(output);
        }
        let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
        let actual = Payload { shape, words: frozen.as_slice() };
        self.check(&actual, keys, ledger, cancel).map_err(cancel_at(ErrorStage::CandidateValidation))?;
        let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
        Ok(PreparedRegion { words, shape })
    }

    fn write(&self, shape: Shape, output: Option<&mut [u32]>, cancel: CancellationToken<'_>) -> Result<usize> {
        let mut writer = Writer::new(output, shape.records, cancel);
        for &rank in self.points.kept() {
            writer.begin_record()?;
            writer.limbs(self.points.record(rank)?)?;
        }
        for i in 0..shape.edges {
            writer.begin_record()?;
            let edge = self.edges.edge(i, self.image, self.points, self.atoms)?;
            for index in [edge.endpoints[0], edge.endpoints[1], self.incidence.walk_number(edge.walk)?,
                edge.successor, self.incidence.component_number(edge.left_component)?,
                self.incidence.component_number(edge.right_component)?]
            {
                writer.word(index)?;
            }
            let id = self.edges.source(i, self.atoms)?;
            let curve = self.image.data.raw_record(self.image.data.shape.points + id)?.get(6..).ok_or_else(rejected)?;
            writer.limbs(curve)?;
        }
        for walk in self.incidence.walks() {
            writer.begin_record()?;
            writer.word(walk.left)?;
            writer.word(walk.count)?;
            let mut at = walk.first;
            for _ in 0..walk.count {
                observe(cancel)?;
                writer.word(at)?;
                at = self.edges.edge(at, self.image, self.points, self.atoms)?.successor;
            }
            require(at == walk.first)?;
        }
        for i in 0..shape.components {
            writer.begin_record()?;
            let (kind, members) = self.incidence.component(i)?;
            writer.word(kind)?;
            writer.word(members.len())?;
            writer.limbs(members)?;
        }
        let (records, end) = writer.finish()?;
        require(records == shape.records)?;
        Ok(end)
    }

    fn check(&self, data: &Payload<'_>, keys: &mut Keys<'_, '_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
        data.verify_directory()?;
        self.points.check(data, self.circles, keys, ledger, cancel)?;
        self.edges.check(self.image, self.points, self.atoms, data, self.incidence, keys, ledger, cancel)?;
        self.incidence.check(self.image.source, data, cancel)
    }
}
