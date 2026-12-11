/// 真实材料净距与阈值的关系。查询仅交付命中，其中阈值零时只有等号。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum RoundSegmentClearanceKind {
    Less,
    Equal,
}
