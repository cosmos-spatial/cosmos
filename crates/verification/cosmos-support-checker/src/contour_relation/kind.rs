/// 完整识别的成功类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContourRelationConclusionKind {
    NoRelation,
    HasRelation,
}

/// 原始批次中各轮廓自身关系的成功类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContourSelfRelationConclusionKind {
    NoSelfRelation,
    HasSelfRelation,
}

/// 一处实际关系的有限类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContourRelationKind {
    Crossing,
    Contact,
    Overlap,
}

/// 一次真实经过相对于本次原始输入的位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContourPassageKind {
    Interior,
    Join,
    OpenStart,
    OpenEnd,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum RelationScope {
    EntireBatch,
    AcrossContours,
}
