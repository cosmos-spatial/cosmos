use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{Domain, Position};

/// 具体域内的半开定位范围；不持有任意旁列的读写授权。
/// Copy不要求K可复制，寿命绑定域，始终offset<=len、count<=len-offset。
pub struct DomainRange<'d, K> {
    domain: &'d Domain<K>,
    offset: u64,
    count: u64,
}

impl<K> Copy for DomainRange<'_, K> {}
impl<K> Clone for DomainRange<'_, K> { fn clone(&self) -> Self { *self } }

impl<'d, K> DomainRange<'d, K> {
    pub(crate) fn new(domain: &'d Domain<K>, offset: u64, count: u64) -> Self { Self { domain, offset, count } }
    /// 原域绝对起点，O(1)。
    pub fn offset(self) -> u64 { self.offset }
    /// 精确元素数，O(1)。
    pub fn len(self) -> u64 { self.count }
    /// 范围是否为空，O(1)。
    pub fn is_empty(self) -> bool { self.count == 0 }

    /// 先核相对界再合成绝对范围；末端空合法，越界IIV，O(1)，无申请。
    pub fn subrange(self, offset: u64, count: u64) -> Result<Self> {
        if offset > self.count || count > self.count - offset { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        self.domain.range(self.offset + offset, count)
    }

    /// 分成同源、无交叠且并为原范围的两段；at可在两端，越界IIV，O(1)。
    pub fn split_at(self, at: u64) -> Result<(Self, Self)> {
        if at > self.count { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        Ok((self.subrange(0, at)?, self.subrange(at, self.count - at)?))
    }

    /// 相对位置须严格小于count；空范围不可读取，越界IIV，O(1)。
    pub fn relative_position(self, index: u64) -> Result<Position<'d, K>> {
        if index >= self.count { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        self.domain.position(self.offset + index)
    }
}
