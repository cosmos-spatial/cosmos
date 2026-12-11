use crate::U64KeySource;
use super::U64PropertyView;

impl<'v, K> U64KeySource<'v, K> {
    /// 直接借真实来源已有域及原值，不建立第二个身份或接受外来旁列。
    /// O(1)，无分配、回调或共享写。视图保留实际来源/原值借用；值精确，
    /// 包括0/MAX；来源移动及冲突写受原生借用约束，不签发业务资格。
    pub fn scalar_property<'d>(&'d self) -> U64PropertyView<'d, 'v, K> {
        let domain = self.domain();
        let values = self.values();
        let assembled = U64PropertyView { domain, values };
        assembled
    }
}
