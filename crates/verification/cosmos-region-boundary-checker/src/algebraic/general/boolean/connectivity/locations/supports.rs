//! 每一原始支撑与圆盘之和的相对位置。整圆以 through 为参考点，没有接缝。
use super::*;
use crate::segment_profile::RoundSupport;
use cosmos_foundation::{Error,ErrorCode};

pub(super) fn admit(
    index:&PublishedRegionConnectivity<'_>, supports:&[RoundSupport],
    cancel:CancellationToken<'_>,outer:u64,query:Query,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    if supports.len()>u32::MAX as usize {
        return Err(Error { code:ErrorCode::InputSizeExceeded,stage:Some(ErrorStage::InputValidation),input_index:None });
    }
    strokes::budget(index,supports,cancel,outer,WORKING_SET_LIMIT,query)
}

impl PublishedRegionConnectivity<'_> {
    /// @brief 依原序给出每项材料的六分类及支撑首尾归属。零径仍校验。
    /// @pre outer 已计门面。点重复自身，圆重复 through。有向弧不取弦。
    /// @post 结果借用当前目录，失败、取消均无部分输出。
    /// @complexity N 项与单调片、K 对跨组候选，O((N+K) log(N+1))，另计端点定位与精确位长。
    pub fn classify_round_supports(
        &self, supports:&[RoundSupport], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentPlacements<'_>> {
        let query = Query::Placement;
        let ledger = admit(self,supports,cancel,outer,query)?;
        Ok(strokes::execute(self,supports,cancel,&ledger,query,|| {})?.0)
    }

    /// @brief 按原号核销命中的全部真边及进入标记。零径为空行。
    /// @complexity H 次命中另加 O(H log(H+1)) 排序与线性暂存。稠密盒可能二次。
    /// @thread_safety 同步只读，暂存独占。核验或容量失败不移交结果。
    pub fn trace_round_supports(
        &self, supports:&[RoundSupport], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentTrace<'_>> {
        let query = Query::Trace;
        let ledger = admit(self,supports,cancel,outer,query)?;
        let (placements,hits) = strokes::execute(self,supports,cancel,&ledger,query,|| {})?;
        Ok(RegionRoundSegmentTrace { placements,hits })
    }

    /// @brief 保留分类及首尾，给出到全部真边的有界间距。上限可为零。
    /// @post 原材料相遇为零，缺少点对另记。区间上下界均严格，确值可等于限值。
    /// @complexity K 为扩大闭盒候选，另计 O(K log(limit_nm+2)) 次精确阈值判别。
    /// @thread_safety 同步只读，失败、取消不移交任何结果。
    pub fn round_support_boundary_gaps(
        &self, supports:&[RoundSupport], limit_nm:u32, cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentGaps<'_>> {
        let query = Query::Gaps(limit_nm);
        let ledger = admit(self,supports,cancel,outer,query)?;
        let (placements,words) = strokes::execute(self,supports,cancel,&ledger,query,|| {})?;
        Ok(RegionRoundSegmentGaps { placements,words,limit_nm })
    }
}
