use super::SourceTreeNodePosition;

impl<K> Copy for SourceTreeNodePosition<'_, '_, '_, '_, K> {}
impl<K> Clone for SourceTreeNodePosition<'_, '_, '_, '_, K> {
    /// 复制同一活跃树借用及下标，不改变身份；O(1)，无申请或共享写。
    fn clone(&self) -> Self {
        let cloned = *self;
        cloned
    }
}
impl<K> SourceTreeNodePosition<'_, '_, '_, '_, K> {
    /// 精确返回本树局部下标；O(1)，不转移到另一树或原始 Source 的身份。
    pub fn index(self) -> usize { self.index }
}
