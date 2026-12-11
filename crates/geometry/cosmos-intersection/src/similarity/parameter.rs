//! 矩阵准入及共享的线性作用原语。

use crate::overlap_preflight::observe;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, IntegerSign, RationalRef, RationalSlot, same_rational};

/// g(x)=Ax+t，A=((a,−εb),(b,εa))，ε 为 ±1。
/// 私有参数仅借已规范有理输入。非零首列保证 AᵀA=sI、s=a²+b²>0 及可逆。
pub struct RationalSimilarity<'a, 'n, 'd> {
    pub(super) a: &'a RationalRef<'n, 'd>,
    pub(super) b: &'a RationalRef<'n, 'd>,
    pub(super) translation: [&'a RationalRef<'n, 'd>; 2],
    reflected: bool,
}

impl<'a, 'n, 'd> RationalSimilarity<'a, 'n, 'd> {
    /// 从首列与旋向构造，排除零线性部分。固定时间，无工作区，先观察取消。
    pub fn from_column(
        [a, b]: [&'a RationalRef<'n, 'd>; 2],
        reflected: bool,
        translation: [&'a RationalRef<'n, 'd>; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        if zero(a) && zero(b) {
            return Err(invalid());
        }
        Ok(Self {
            a,
            b,
            translation,
            reflected,
        })
    }

    /// 检查完整矩阵满足相似准入。非零首列的正交等长向量恰为其正/负四分之一转向。
    /// 对规范有理分量比较身份，O(K) 字时间、O(1) 控制空间，K 为输入字数。
    /// 不申请工作区、不写输入；剪切、异向缩放和奇异矩阵报告 ContractMismatch。
    pub fn from_matrix(
        [[a, c], [b, d]]: [[&'a RationalRef<'n, 'd>; 2]; 2],
        translation: [&'a RationalRef<'n, 'd>; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut value = Self::from_column([a, b], false, translation, cancel)?;
        if same_rational(c, &b.negated(cancel)?, cancel)? && same_rational(d, a, cancel)? {
            return Ok(value);
        }
        if same_rational(c, b, cancel)? && same_rational(d, &a.negated(cancel)?, cancel)? {
            value.reflected = true;
            return Ok(value);
        }
        Err(invalid())
    }

    /// 读取方向翻转条件，等价于 det(A)<0。
    pub fn reverses_orientation(&self) -> bool {
        self.reflected
    }

    pub(super) fn linear<'o>(
        &self,
        axis: usize,
        [x, y]: [&RationalRef<'_, '_>; 2],
        out: RationalSlot<'o>,
        [p, q]: [&mut RationalSlot<'_>; 2],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<RationalRef<'o, 'o>> {
        let (first, second, subtract) = if axis == 0 {
            (self.a, self.b, !self.reflected)
        } else {
            (self.b, self.a, self.reflected)
        };
        let left = ops.mul(first, x, p.reborrow())?;
        let right = ops.mul(second, y, q.reborrow())?;
        if subtract {
            ops.sub(&left, &right, out)
        } else {
            ops.add(&left, &right, out)
        }
    }

    pub(super) fn scale<'o>(
        &self,
        out: RationalSlot<'o>,
        [p, q]: [&mut RationalSlot<'_>; 2],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<RationalRef<'o, 'o>> {
        let a2 = ops.mul(self.a, self.a, p.reborrow())?;
        let b2 = ops.mul(self.b, self.b, q.reborrow())?;
        ops.add(&a2, &b2, out)
    }
}

pub(super) fn zero(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), IntegerSign::Zero)
}

pub(super) fn invalid() -> Error {
    Error::new(ErrorCode::ContractMismatch)
}
