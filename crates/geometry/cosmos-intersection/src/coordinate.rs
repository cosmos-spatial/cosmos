//! 坐标的私有组合和读取时重新受检的二次比较视图。
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef, rational_square_capacity};

/// 由载体构造路径产生的精确坐标；没有任意分量/分支组装入口。
/// 保存规范有理数，或 a±√b（b>0 且非平方）；仅借独立输出幅值。
/// 私有字段与只读借用维持形成时资格，不保存自引用或输入/工作区引用。
pub struct ExactCoordinate<'o> {
    pub(crate) center: RationalRef<'o, 'o>,
    pub(crate) radical: Option<(QuadraticBranch, RationalRef<'o, 'o>)>,
}

impl<'o> ExactCoordinate<'o> {
    /// 借出已验证的中心及可选有符号根项，供精确值存储移交。O(1)，不借用工作区。
    pub fn components(&self) -> (&RationalRef<'o, 'o>, Option<(QuadraticBranch, &RationalRef<'o, 'o>)>) {
        (&self.center, self.radical.as_ref().map(|(branch, value)| (*branch, value)))
    }

    /// 移交规范有理描述符。幅值仍只借原输出，O(1)，无工作区。
    pub fn into_components(self) -> (RationalRef<'o, 'o>, Option<(QuadraticBranch, RationalRef<'o, 'o>)>) {
        (self.center, self.radical)
    }

    /// 有理退化时借出准确有理坐标；无理时返回 None，O(1)，无写入/分配。
    pub fn as_rational(&self) -> Option<&RationalRef<'o, 'o>> {
        if self.radical.is_none() {
            Some(&self.center)
        } else {
            None
        }
    }

    /// 读取时分类所需 S/R/C 三槽容量；有理坐标不需要分类槽。
    /// O(1)，无分配或写入；根分类失败保留原错误，不签发不受检资格。
    pub fn view_capacity(&self) -> Result<Option<(NaturalCapacity, NaturalCapacity, NaturalCapacity)>> {
        self.radical
            .as_ref()
            .map(|(_, b)| rational_square_capacity(b))
            .transpose()
    }

    /// 创建可直接传入 compare_quadratic 的受检视图；无理分支重新核 b>0 且非平方。
    /// 三槽预初始化、相互独占且与活输入/输出分离，容量按 view_capacity 取得。
    /// 先取消，错误原传；失败无视图、槽可脏；结果只借 self，可立即复用分类槽。
    /// K 为根内数分量位长，时间 O(K²)、工作 O(K) 位；有理分支 O(1)。
    /// 无分配/unsafe/共享可写状态；同一分类区一次仅供一个调用。
    pub fn quadratic_view<'s>(
        &'s self,
        root: &mut [u32],
        remainder: &mut [u32],
        threshold: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<QuadraticRef<'s, 'o, 'o>> {
        if cancel.is_cancelled() {
            return Err(Error::new(ErrorCode::Cancelled));
        }
        match &self.radical {
            None => Ok(QuadraticRef::rational(&self.center)),
            Some((branch, b)) => {
                let (s, r, c) = rational_square_capacity(b)?;
                QuadraticRef::irrational(&self.center, *branch, b, root, remainder, threshold, &s, &r, &c, cancel)
            }
        }
    }
}
