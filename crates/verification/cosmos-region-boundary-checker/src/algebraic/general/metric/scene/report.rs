use super::{SceneRule, error, image::Image};
use crate::{RegionRelation, error::{capacity_error, observe, observe_at, require}};
use crate::algebraic::general::{WORKING_SET_LIMIT, metric::PublishedAlgebraicNearestPoints};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};

/// 本次完整闭邻域，加上明确指定的关系和全局违规。结果不持有输入引用。
pub struct SceneReport(pub(super) SharedBuffer<u32>);

/// 九格的行和列对应 indices 的前后位置。规则方向从原规则另读。
#[derive(Clone, Copy, Debug)]
pub struct ScenePair<'a> {
    pub indices: [u32; 2],
    pub ids: [u64; 2],
    pub relation: RegionRelation,
    /// 材料距离相对邻域半径的次序。任侧为空时无距离。
    pub distance_order: Option<Ordering>,
    /// 冲突规则原号。先列全批再列指定，各组保持输入顺序。
    pub conflicts: &'a [u32],
    pub has_boundary_witness: bool,
}

impl ScenePair<'_> {
    /// 仅由非空材料之间的实际净距判断，不因规则指定而成为邻居。
    pub fn is_neighbor(&self) -> bool {
        self.distance_order.is_some_and(|v| v != Ordering::Greater)
    }
}

impl SceneReport {
    fn image(&self) -> Image<'_> { Image::read(self.0.as_slice()).expect("已核场景目录") }

    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }
    pub fn object_count(&self) -> usize { self.image().objects }
    pub fn rule_count(&self) -> usize { self.image().rules }
    pub fn pair_count(&self) -> usize { self.image().pairs }
    pub fn conflict_count(&self) -> usize { self.image().hits.len() }
    pub fn radius_nm(&self) -> u64 { self.image().radius }
    /// 两轴闭盒相交数，不另计盒外的指定对。
    pub fn candidate_pairs(&self) -> u64 { self.image().candidates }
    pub fn object_id(&self, index: usize) -> Option<u64> { self.image().id(index) }
    pub fn rule(&self, index: usize) -> Option<SceneRule> { self.image().rule(index) }
    /// O(1) 取得一件对象涉及的升序关系行号，包括远端的指定对和全批冲突。
    pub fn incident(&self, index: usize) -> Option<&[u32]> { self.image().incident(index) }

    /// 只读借用，O(1) 取一行。超出本报告范围返回 None。
    pub fn pair(&self, index: usize) -> Option<ScenePair<'_>> {
        let image = self.image();
        let row = image.row(index)?;
        let [i, j] = row.pair;
        Some(ScenePair {
            indices: row.pair, ids: [image.id(i as usize)?, image.id(j as usize)?],
            relation: row.matrix, distance_order: row.order,
            conflicts: &image.hits[row.hits[0] as usize..row.hits[1] as usize],
            has_boundary_witness: row.proof[1] != row.proof[2],
        })
    }

    /// 从非空材料取回一组精确达值点。空侧没有点对，越界为错误。
    pub fn nearest(&self, row: usize) -> Result<Option<PublishedAlgebraicNearestPoints>> {
        self.witness_with_outer(row, false, CancellationToken::empty(), 0)
    }

    /// 正包覆余量规则还保留两真边界的达值点对。没有该量测时返回 None。
    pub fn nearest_boundaries(&self, row: usize) -> Result<Option<PublishedAlgebraicNearestPoints>> {
        self.witness_with_outer(row, true, CancellationToken::empty(), 0)
    }

    /// @brief 复制指定行的一组已核见证，单独持有，与原场景可任意先后释放。
    /// @pre outer 保留上层仍活的控制和其他对象，报告自身与取消状态由本层计入。
    /// @complexity O(W) 时间与存储，W 仅为该见证字数。取消或预算失败保留原报告。
    #[doc(hidden)]
    pub fn witness_with_outer(
        &self, index: usize, boundary: bool, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<Option<PublishedAlgebraicNearestPoints>> {
        observe(cancel)?;
        let image = self.image();
        let row = image.row(index).ok_or_else(error)?;
        let k = usize::from(boundary);
        let src = &image.data[row.proof[k] as usize..row.proof[k + 1] as usize];
        if src.is_empty() { return Ok(None); }
        let local = size_of::<(
            [Image<'_>; 4], [super::evaluate::Row; 3], [CancellationToken<'_>; 5],
            [BudgetedBuffer<'_, u32, Building>; 3], [BudgetedBuffer<'_, u32, Frozen>; 4],
            [PreparedResult<'_, u32>; 3], [ResourceLedger; 3], [usize; 48],
            [Result<Option<PublishedAlgebraicNearestPoints>>; 5],
        )>() as u64;
        let fixed = [local, resource_entry_control_cost::<u32>()?, shared_result_control_cost::<u32>()?]
            .into_iter().try_fold(outer, |a, b| a.checked_add(b).ok_or_else(capacity_error))?;
        let borrowed = self.allocation_bytes().checked_add(size_of::<Self>() as u64)
            .and_then(|n| n.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        let result = (|| {
            let mut output = BudgetedBuffer::try_allocate(&ledger, BufferLayout::for_capacity(src.len() as u64)?)?;
            let mut loan = output.loan();
            for block in src.chunks(256) {
                observe(cancel)?;
                for &digit in block { loan.append(digit)?; }
            }
            let frozen = output.freeze(src.len()).map_err(|(e, _)| e)?;
            require(frozen.as_slice() == src)?;
            let pending = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
            observe_at(cancel, ErrorStage::Commit)?;
            pending.finish_for_return().map(PublishedAlgebraicNearestPoints).map(Some).map_err(|(e, _)| e)
        })();
        if result.is_err() { ledger.seal()?; }
        result
    }
}
