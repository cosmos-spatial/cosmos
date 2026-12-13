use crate::ClearanceSupport;
use super::Factor;
use cosmos_foundation::Result;
use cosmos_pointset::Point;
use cosmos_support_checker::DirectedFragment;

/// 两个域端、四个端点圆根、两个方向界、内外圆各两个根。
pub const MAX_EVENTS: usize = 12;

/// 绑定构造与检查的原始源值。禁止未检查坐标进入定宽算术。
#[derive(Clone, Copy)]
pub struct Query {
    pub(super) path: [Point; 2],
    pub(super) target: ClearanceSupport,
    pub(super) threshold: u32,
}

impl Query {
    pub fn new(path: [Point; 2], target: DirectedFragment, threshold: u32) -> Result<Self> {
        Self::from_support(path, ClearanceSupport::Fragment(target), threshold)
    }

    pub fn from_support(path: [Point; 2], target: ClearanceSupport, threshold: u32) -> Result<Self> {
        target.validate()?;
        Ok(Self { path, target, threshold })
    }

    pub fn path(self) -> [Point; 2] { self.path }
    pub fn target(self) -> ClearanceSupport { self.target }
    pub fn threshold(self) -> u32 { self.threshold }
}

/// 依次为两端、两道方向或投影界、外界与内界。仅长弧取方向半平面的并。
pub struct Candidate {
    pub factors: [Factor; 6],
    pub union: bool,
    /// 0、1 表示域端。第 i 项的根编号为 2+2i、3+2i，线性项只使用前者。
    pub order: [u8; MAX_EVENTS],
    pub len: usize,
}
