use crate::EventMerge;

/// 由完整闭盒候选和同批精确归并产生的事件事实。私有字段绑定原始输入、事件和位长。
pub struct CompleteEventMerge<'b, 'o, 'a, 'n, 'd> {
    pub(super) events: EventMerge<'b, 'o, 'a, 'n, 'd>,
    pub(crate) carrier_bits: u64,
    pub(crate) point_bits: u64,
    pub(crate) circles: usize,
}

impl<'b, 'o, 'a, 'n, 'd> CompleteEventMerge<'b, 'o, 'a, 'n, 'd> {
    /// 借出原子事件、开边及有向来源。所有索引归属于本批。
    pub fn events(&self) -> &EventMerge<'b, 'o, 'a, 'n, 'd> {
        &self.events
    }
}
