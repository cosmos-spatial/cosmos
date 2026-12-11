use super::super::OwnedSourceTreeNodePosition;
impl<K> Copy for OwnedSourceTreeNodePosition<'_, '_, K> {}
impl<K> Clone for OwnedSourceTreeNodePosition<'_, '_, K> {
    /// 复制同一Reader借用，不改变身份；O(1)，无申请或共享写。
    fn clone(&self) -> Self { let cloned = *self; cloned }
}
impl<K> OwnedSourceTreeNodePosition<'_, '_, K> {
    /// 返回当前Reader内编号；O(1)，不形成跨Reader身份。
    pub fn index(self) -> usize { self.index }
}
