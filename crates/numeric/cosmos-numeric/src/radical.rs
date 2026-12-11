//! 只供精确比较的借用实根式，允许有理平方。
use crate::{IntegerSign, QuadraticBranch, QuadraticRef, RationalRef};
use cosmos_foundation::{Error, ErrorCode, Result};

/// 规范有理数或 `a±√b`，其中 `b>0`。此视图不承载二次域资格。
/// 保留原有理分量的借用，不构造根、不申请幅值，也不转移所有权。
#[derive(Clone, Copy)]
pub struct RadicalRef<'a, 'n, 'd> {
    center: &'a RationalRef<'n, 'd>,
    radicand: Option<&'a RationalRef<'n, 'd>>,
    sign: IntegerSign,
}

impl<'a, 'n, 'd> RadicalRef<'a, 'n, 'd> {
    /// 借用正根内数及根号分支；允许准确有理平方。检查为 O(1)，不写入。
    pub fn new(
        center: &'a RationalRef<'n, 'd>,
        branch: QuadraticBranch,
        radicand: &'a RationalRef<'n, 'd>,
    ) -> Result<Self> {
        if !matches!(radicand.numerator().sign(), IntegerSign::Positive) {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(Self {
            center,
            radicand: Some(radicand),
            sign: branch.sign(),
        })
    }

    pub(crate) fn center(self) -> &'a RationalRef<'n, 'd> {
        self.center
    }
    pub(crate) fn radicand(self) -> Option<&'a RationalRef<'n, 'd>> {
        self.radicand
    }
    pub(crate) fn sign(self) -> IntegerSign {
        self.sign
    }
}

impl<'a, 'n, 'd> From<&QuadraticRef<'a, 'n, 'd>> for RadicalRef<'a, 'n, 'd> {
    fn from(value: &QuadraticRef<'a, 'n, 'd>) -> Self {
        Self {
            center: value.center(),
            radicand: value.radicand(),
            sign: value.sign(),
        }
    }
}
