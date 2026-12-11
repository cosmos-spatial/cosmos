use crate::ExactPoint;

/// 有向非整圆弧中点的精确域分类。
pub enum ArcMidpoint<'o> {
    /// 唯一位于开弧内的中点，可重借作既有点输入。
    InDomain(ExactPoint<'o>),
    /// 中点的整点域超出所支持的有理及共同二次域。
    OutsideDomain,
}
