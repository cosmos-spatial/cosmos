use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::{DirectedGraphSource,DirectedRenumberedGraphCandidateView,OriginalSourceKind};
use cosmos_index::Domain;
use super::{DirectedRenumberedGraphResult,DirectedRenumberedGraphReader,checked::observe};
impl DirectedRenumberedGraphResult{
    /// 从最终共享片建立本次独立Source/R；完整端点扫描O(m)，无申请或自引用。
    /// 先取消，设施错误原传；借用结果保活全部片，绝不复活旧Source位置身份。
    pub fn reader<'r>(&'r self,cancel:CancellationToken<'_>)->Result<DirectedRenumberedGraphReader<'r>>{
        let operation=observe(cancel);operation?;let owner=&self.owner;let packed=owner.as_slice();
        let decoded=DirectedRenumberedGraphCandidateView::from_packed(packed,cancel);let candidate=decoded?;let candidate_ref=&candidate;
        let shape_result=candidate_ref.shape();let shape=shape_result?;let(n,m,r,lv,le)=shape;let _=(m,lv,le);
        let source_words_result=candidate_ref.sources();let source_words=source_words_result?;
        let target_words_result=candidate_ref.targets();let target_words=target_words_result?;
        let source_result=DirectedGraphSource::new(n,source_words,target_words,cancel);let source=source_result?;
        let originals=Domain::<OriginalSourceKind>::new(r);let assembled=DirectedRenumberedGraphReader{candidate,source,originals};Ok(assembled)
    }
}
impl DirectedRenumberedGraphReader<'_>{
    pub fn source(&self)->&DirectedGraphSource<'_>{&self.source}
    pub fn originals(&self)->&Domain<OriginalSourceKind>{&self.originals}
}
