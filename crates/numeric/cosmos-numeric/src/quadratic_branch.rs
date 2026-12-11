//! 无理二次计算形式的两个非零根分支。
use crate::IntegerSign;

/// 仅表示 a−√b 或 a+√b；有理分支没有此标记。
#[derive(Clone, Copy)]
pub enum QuadraticBranch {
    Negative,
    Positive,
}

impl QuadraticBranch {
    pub(crate) fn sign(self) -> IntegerSign {
        match self { Self::Negative => IntegerSign::Negative, Self::Positive => IntegerSign::Positive }
    }
}
