use crate::PublishedRegion;

/// 外扩入口与其同次经核原料的绑定，随发布对象移交。
pub(super) enum OffsetOrigin {
    Empty,
    /// 原料由同一份已核凸点环持有。
    Compact,
    Region(PublishedRegion),
}
