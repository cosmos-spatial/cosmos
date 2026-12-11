//! 可覆写的调用方有理槽，只记成功写入的规范前缀。

use super::{
    RationalRef,
    accumulator::{prefix, read},
};
use crate::{IntegerSign, RationalSlot, common::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 在安全的已初始化独占槽中保留一项规范有理值及其有效前缀描述。
/// 空槽数学值为零，无需改写底层字。构造、读取及移动不转移存储所有权。
pub struct FieldCell<'a> {
    slot: RationalSlot<'a>,
    active: Option<(IntegerSign, usize, usize)>,
    failed: bool,
}

impl<'a> FieldCell<'a> {
    /// 初始为规范零，未访问任何幅值。
    pub fn new(slot: RationalSlot<'a>) -> Self {
        Self {
            slot,
            active: None,
            failed: false,
        }
    }

    /// 复制规范有理值，成功才保存其前缀。失败禁止读取，直至新一次赋值成功。
    /// 每至多 256 字观察取消。短容量保留原错误，不读未验证的旧幅值。
    pub fn assign(
        &mut self,
        value: &RationalRef<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        self.active = None;
        self.failed = true;
        observe(cancel)?;
        if !matches!(value.numerator().sign(), IntegerSign::Zero) {
            let copied = value.copy_to(self.slot.reborrow(), cancel)?;
            self.active = Some(prefix(&copied));
        }
        self.failed = false;
        Ok(())
    }

    /// 只读重借有效前缀。O(1)，暂时阻止同一槽被覆写。
    pub fn value(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        observe(cancel)?;
        if self.failed {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        read(self.active, &self.slot, cancel)
    }
}
