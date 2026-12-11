use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use super::super::{OwnedSourceTreeReader, OwnedSourceTreeNodeKind, OwnedSourceTreeNodePosition};
use super::checked::to_node_index;

impl<'r, K> OwnedSourceTreeReader<'r, K> {
    /// 从同一结果树片 重建 O(1) 解释，不重扫全树；坏形状映射为已检IIV。
    /// const 空token只用于检查成功后的独立查询，不续用已取消的旧调用。
    /// 结果块及新Source借用持续有效；无申请、缓存、写入或共享可写状态。
    fn read_view<'t>(&'t self) -> Result<SourceTreeCandidateView<'t, 'r, 't, K>> {
        let source = &self.source;
        let packed = self.tree;
        let token = const { CancellationToken::empty() };
        let decoded = SourceTreeCandidateView::from_packed(source, packed, token);
        match decoded {
            Ok(view) => Ok(view),
            Err(_rejected) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
        }
    }

    /// 返回同一已检树的实际节点数；空树为0，内部形状失效为IIV。
    /// O(1) 时间/空间，无申请或共享写，不建立第二套长度解释或资格。
    pub fn node_count(&self) -> Result<usize> {
        let decoded = self.read_view();
        let view = decoded?;
        let view_ref = &view;
        let count = view_ref.node_count();
        Ok(count)
    }

    /// 仅为 index<count 形成绑定当前实际Reader的节点位置；越界为IIV。
    /// 借用保持本树对象，含空树0与usize::MAX；O(1)，无申请或共享写。
    pub fn node_position<'t>(&'t self, index: usize) -> Result<OwnedSourceTreeNodePosition<'t, 'r, K>> {
        let counted = self.node_count();
        let count = counted?;
        let invalid = index >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let position = OwnedSourceTreeNodePosition { reader: self, index };
        Ok(position)
    }

    /// 先核实际树身份再读取精确叶/分支；外Reader位置优先ContractMismatch。
    ///
    /// 两个活借用的非零Checked仅比较薄指针，不解引用或整数化地址；同源
    /// 同值仍为异树。局部形状、范围/孩子/叶源失配为IIV，失败保持Checked。
    /// 叶借Reader新来源，孩子绑定当前self；不重证全局覆盖或签发新资格。
    /// 时间/额外空间O(1)，无申请、扩容、递归、回调或共享可写状态。
    pub fn read_node<'t, 'p, 'pr>(&'t self,
        position: OwnedSourceTreeNodePosition<'p, 'pr, K>,
    ) -> Result<OwnedSourceTreeNodeKind<'t, 'r, K>> {
        let actual = self as *const OwnedSourceTreeReader<'r, K>;
        let expected = position.reader as *const OwnedSourceTreeReader<'pr, K>;
        let actual_thin = actual as *const ();
        let expected_thin = expected as *const ();
        let same = core::ptr::eq(actual_thin, expected_thin);
        if !same { return Err(Error::new(ErrorCode::ContractMismatch)); }
        let node = position.index;
        let decoded = self.read_view();
        let view = decoded?;
        let view_ref = &view;
        let count = view_ref.node_count();
        let mut invalid = node >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let mut numeric = view_ref.right_value(node);
        let right = numeric?;
        numeric = view_ref.left_or_source_value(node);
        let left = numeric?;
        let is_leaf = right == 0;
        let kind;
        if is_leaf {
            let source = &self.source;
            let located = source.position(left);
            let source_position = located?;
            kind = OwnedSourceTreeNodeKind::Leaf { source: source_position };
        } else {
            let mut converted = to_node_index(left);
            let left_index = converted?;
            converted = to_node_index(right);
            let right_index = converted?;
            invalid = left_index == right_index;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            invalid = left_index <= node;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            invalid = left_index >= count;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            invalid = right_index <= node;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            invalid = right_index >= count;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            let left_position = OwnedSourceTreeNodePosition { reader: self, index: left_index };
            let right_position = OwnedSourceTreeNodePosition { reader: self, index: right_index };
            kind = OwnedSourceTreeNodeKind::Branch { left: left_position, right: right_position };
        }
        Ok(kind)
    }
}
