use cosmos_foundation::Result;
use crate::{Domain, Position};
use crate::u64_common::{read_u64, to_u64, to_usize};

/// 私藏新具体域及其真实只读整数键，不能用外来域与任意同长旁列拼装。
///
/// 无Clone/Copy/重绑入口；Position借本对象内的域，阻止来源移动或销毁。
/// 输入借用期间键不可修改；本类型不证明业务版本或结构Checker资格。
pub struct U64KeySource<'a, K> {
    domain: Domain<K>,
    keys: &'a [u64],
}

impl<'a, K> U64KeySource<'a, K> {
    /// 仅crate内部借出实际已有域，O(1)，不允许重绑或旁列拼装。
    pub(crate) fn domain(&self) -> &Domain<K> { &self.domain }

    /// 仅库内借真实原值，O(1)，保持原切片寿命，不开放重绑或写入。
    pub(crate) fn values(&self) -> &'a [u64] { self.keys }

    /// 对实际切片长度受检转换后建立新域；O(1)，无申请、回调或共享可变状态。
    /// 全部u64键精确比较，含0/MAX；长度不可表示返回表示容量错误。
    pub fn new(keys: &'a [u64]) -> Result<Self> {
        let len = keys.len();
        let converted = to_u64(len);
        let len64 = converted?;
        let domain = Domain::new(len64);
        let assembled = Self { domain, keys };
        Ok(assembled)
    }

    /// 真实键数量，O(1)，不改变来源身份。
    pub fn len(&self) -> u64 { self.domain.len() }

    /// 形成借本来源的范围内位置；index>=len返回IIV，O(1)。
    pub fn position(&self, index: u64) -> Result<Position<'_, K>> {
        self.domain.position(index)
    }

    /// 先核具体来源再核范围；错源ContractMismatch，O(1)。
    pub fn resolve(&self, position: Position<'_, K>) -> Result<u64> {
        self.domain.resolve(position)
    }

    /// 核同源后读取真实键；无申请，O(1)，错源优先于内部范围错误。
    pub fn read(&self, position: Position<'_, K>) -> Result<u64> {
        let resolved = self.resolve(position);
        let index = resolved?;
        self.key_raw(index)
    }

    /// 私有TCB读取仍受检转换和切片范围，不用下标panic代替失败。
    pub(crate) fn key_raw(&self, index: u64) -> Result<u64> {
        let converted = to_usize(index);
        let machine_index = converted?;
        let keys = self.keys;
        read_u64(keys, machine_index)
    }
}
