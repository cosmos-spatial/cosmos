use crate::Domain;

/// 指定活跃具体域中的范围内u64位置；复制不要求K可复制。
/// 不表示永久实体身份、原始输入索引或任意旁列访问权。
pub struct Position<'d, K> {
    domain: &'d Domain<K>,
    index: u64,
}

impl<K> Copy for Position<'_, K> {}
impl<K> Clone for Position<'_, K> { fn clone(&self) -> Self { *self } }

impl<'d, K> Position<'d, K> {
    pub(crate) fn new(domain: &'d Domain<K>, index: u64) -> Self { Self { domain, index } }
    pub(crate) fn source(self) -> &'d Domain<K> { self.domain }
    /// 返回精确局部位置；O(1)，不解除来源绑定。
    pub fn index(self) -> u64 { self.index }
}
