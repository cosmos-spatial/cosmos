//! 经过正非平方检查的借用二次标量；不新增持久数值 owner。
use crate::{IntegerSign, NaturalCapacity, RationalRef, QuadraticBranch, SquareClassification,
    classify_rational_square, common::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 规范有理数，或 a±√b 且 b 严格正、非有理平方的受检只读计算形式。
/// 所有分量只借既有 RationalRef；不申请、复制幅值或转移存储释放责任。
/// 字段私有，受检后底层共享借用阻止修改；此类型不签发公开几何身份。
pub struct QuadraticRef<'a, 'n, 'd> {
    center: &'a RationalRef<'n, 'd>,
    radicand: Option<&'a RationalRef<'n, 'd>>,
    sign: IntegerSign,
}

impl<'a, 'n, 'd> QuadraticRef<'a, 'n, 'd> {
    /// 只读借出规范有理中心；O(1)，不改变已受检资格或存储寿命。
    pub fn center(&self) -> &'a RationalRef<'n, 'd> { self.center }
    /// 只读借出正非平方根内数；有理分支返回 None，O(1)，无写入。
    pub fn radicand(&self) -> Option<&'a RationalRef<'n, 'd>> { self.radicand }
    /// 无理分支为根号前的正负号，有理分支为零；O(1)，无写入。
    pub fn sign(&self) -> IntegerSign { self.sign }
    /// 借用既有规范有理输入；O(1)，无工作区、分配或共享写。
    pub fn rational(center: &'a RationalRef<'n, 'd>) -> Self {
        Self { center, radicand: None, sign: IntegerSign::Zero }
    }

    /// 检查 b>0 且不是有理平方，成功才借用形成 a±√b。
    /// 分量须来自既有规范有理入口；三初始化独占槽及数学许可由
    /// `rational_square_capacity(b)` 规划，与全部活输入分离。
    /// 先取消；零、负或平方 b 返回 InternalInvariantViolation，不折叠成无理形式。
    /// 其余容量及底层错误原传；失败不交付标量，工作槽可能被分类改写。
    /// 成功结果只借 center/b，可立即复用或释放三个工作槽；输入不变。
    /// K 为 b 最大分量位数，时间 O(K²)、工作 O(K) 位、控制 O(1)。
    /// 无分配、unsafe 或共享可写状态；分类时工作区须独占。
    pub fn irrational(
        center: &'a RationalRef<'n, 'd>, branch: QuadraticBranch,
        radicand: &'a RationalRef<'n, 'd>,
        root: &mut [u32], remainder: &mut [u32], threshold: &mut [u32],
        root_capacity: &NaturalCapacity, remainder_capacity: &NaturalCapacity,
        threshold_capacity: &NaturalCapacity, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        Self::checked_irrational(center, branch, radicand, root, remainder, threshold,
            root_capacity, remainder_capacity, threshold_capacity, cancel)?
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))
    }

    /// 从已验证的有理分量形成二次值。先观察取消，根内数非正或为有理平方时返回 None。
    /// 工作区错误、算术错误及取消原样返回。分量借用、空间和复杂度沿用 `irrational`。
    pub fn checked_irrational(
        center: &'a RationalRef<'n, 'd>, branch: QuadraticBranch,
        radicand: &'a RationalRef<'n, 'd>,
        root: &mut [u32], remainder: &mut [u32], threshold: &mut [u32],
        root_capacity: &NaturalCapacity, remainder_capacity: &NaturalCapacity,
        threshold_capacity: &NaturalCapacity, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self>> {
        observe(cancel)?;
        if !matches!(radicand.numerator().sign(), IntegerSign::Positive) {
            return Ok(None);
        }
        let classification = classify_rational_square(radicand, root, remainder, threshold,
            root_capacity, remainder_capacity, threshold_capacity, cancel)?;
        if matches!(classification, SquareClassification::Square) {
            return Ok(None);
        }
        Ok(Some(Self { center, radicand: Some(radicand), sign: branch.sign() }))
    }
}
