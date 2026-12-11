/// 两条已发布弧实际围出的开材料。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShellKind { Disk, TwoDiskUnion, TwoDiskIntersection }

/// 严格关系用于签发。等号位于边界，仅用于保守拒绝专用路径。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Relation { Separate, LeftContains, RightContains, Contact, Crossing }

/// 在已验证的查询窗口中，由真实几何确定的一个钻和左壳的关系。
pub(super) enum Effect { Separate, Hole, Delete, Unresolved, Contact }
