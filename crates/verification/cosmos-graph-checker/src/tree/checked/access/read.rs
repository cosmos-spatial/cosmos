use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use super::{CheckedSourceTree, SourceTreeNodeKind, SourceTreeNodePosition, checked::to_node_index};

impl<'s, 'i, 'l, K> CheckedSourceTree<'s, 'i, 'l, K> {
    /// 从同一 Frozen 重建 O(1) 解释，不重扫全树；坏形状映射为已检IIV。
    /// const 空token只用于检查成功后的独立查询，不续用已取消的旧调用。
    /// 原始Source/Frozen借用持续有效；无申请、缓存、写入或共享可写状态。
    fn read_view<'t>(&'t self) -> Result<SourceTreeCandidateView<'s, 'i, 't, K>> {
        let source = self.source;
        let owner_ref = &self.candidate;
        let packed = owner_ref.as_slice();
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

    /// 仅为 index<count 形成绑定当前实际树的节点位置；越界为IIV。
    /// 借用保持本树对象，含空树0与usize::MAX；O(1)，无申请或共享写。
    pub fn node_position<'t>(&'t self, index: usize) -> Result<SourceTreeNodePosition<'t, 's, 'i, 'l, K>> {
        let counted = self.node_count();
        let count = counted?;
        let invalid = index >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let position = SourceTreeNodePosition { tree: self, index };
        Ok(position)
    }

    /// 先核实际树身份再读取精确叶/分支；外树位置优先ContractMismatch。
    ///
    /// 两个活借用的非零Checked仅比较薄指针，不解引用或整数化地址；同源
    /// 同值仍为异树。局部形状、范围/孩子/叶源失配为IIV，失败保持Checked。
    /// 叶复制原's来源借用，孩子绑定当前self；不重证全局覆盖或签发新资格。
    /// 时间/额外空间O(1)，无申请、扩容、递归、回调或共享可写状态。
    pub fn read_node<'t, 'p, 'ps, 'pi, 'pl>(&'t self,
        position: SourceTreeNodePosition<'p, 'ps, 'pi, 'pl, K>,
    ) -> Result<SourceTreeNodeKind<'t, 's, 'i, 'l, K>> {
        let actual = self as *const CheckedSourceTree<'s, 'i, 'l, K>;
        let expected = position.tree as *const CheckedSourceTree<'ps, 'pi, 'pl, K>;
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
            let source: &'s U64KeySource<'i, K> = self.source;
            let located = source.position(left);
            let source_position = located?;
            kind = SourceTreeNodeKind::Leaf { source: source_position };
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
            let left_position = SourceTreeNodePosition { tree: self, index: left_index };
            let right_position = SourceTreeNodePosition { tree: self, index: right_index };
            kind = SourceTreeNodeKind::Branch { left: left_position, right: right_position };
        }
        Ok(kind)
    }
}
