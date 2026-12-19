//! 有理或二次参数转写和同线仿射参数变换。只计算活动值，不接触受信字表。
use crate::line_frame::Arithmetic;
use core::cmp::Ordering::{Equal,Less};
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{IntegerSign, QuadraticBranch};

/// @brief 重建已发布的有理端点或指定支的二次端点。
/// @pre 中心与非负根内数已在本行活动区内。平方根取非负支，原始支号决定加减。
/// @post 返回同一精确值。无根式则不添节点，失败不交付。
/// @complexity 常数次精确操作，另计位长。同步独占，端点应在本行回收前保存。
pub fn lift<K: Arithmetic>(
    w: &mut K, center: K::V, radical: Option<(QuadraticBranch,K::V)>,
) -> Result<K::V> {
    let Some((branch,b)) = radical else { return Ok(center); };
    let root = w.sqrt(b)?;
    match branch {
        QuadraticBranch::Positive => w.add(center,root),
        QuadraticBranch::Negative => w.sub(center,root),
    }
}

fn invalid() -> Error {
    Error { code:ErrorCode::ContractMismatch,stage:Some(ErrorStage::InputValidation),input_index:None }
}

/// 仿射变换只持有原算术区内的值。使用期间必须保留求解结束时的活动前缀。
pub struct Change<V> {
    scale: V,
    offset: V,
    reverse: bool,
}

impl<V: Copy> Change<V> {
    /// @brief 解 O+t d=P+s e 的恒等式 s=a t+b，空集也须先判同线。
    /// @pre 两帧均为规范有理值，方向非零，read 只精确导入所选分量。
    /// @post a 非零且另一坐标恒等，给出同一直线的双射。异线按输入合同拒绝。
    /// @complexity 常数次精确操作，另计位长。工作区由调用方同步独占。
    pub fn new<K: Arithmetic<V=V>>(
        w: &mut K, old: [RationalInputLimbs<'_>;4], target: [RationalInputLimbs<'_>;4],
        mut read: impl FnMut(&mut K, RationalInputLimbs<'_>) -> Result<V>,
    ) -> Result<Self> {
        let i = usize::from(matches!(target[2].sign,IntegerSign::Zero));
        let j = 1-i;
        if matches!(old[2+i].sign,IntegerSign::Zero) { return Err(invalid()); }
        let (u,v) = (read(w,old[i])?,read(w,target[i])?);
        let (x,y) = (read(w,old[i+2])?,read(w,target[i+2])?);
        let (other,origin) = (read(w,old[j])?,read(w,target[j])?);
        let (d,e) = (read(w,old[j+2])?,read(w,target[j+2])?);
        let scale = w.div(x,y)?;
        let delta = w.sub(u,v)?;
        let offset = w.div(delta,y)?;
        let shift = w.mul(offset,e)?;
        let slope = w.mul(scale,e)?;
        if w.compare(slope,d)? != Equal { return Err(invalid()); }
        let base = w.add(origin,shift)?;
        if w.compare(base,other)? != Equal { return Err(invalid()); }
        Ok(Self { scale,offset,reverse:w.sign(scale)? == Less })
    }

    /// @brief 由输出行号决定原行和端点次序，保持每个点的物理位置。
    /// @pre 同一算术区仍保留变换系数，read 提供原目录第 i 行的两个只读记录。
    /// @post 负比例同时反转行序和两端。任一失败都不能交付部分区间。
    /// @complexity 每行两次导入及仿射变换，另计实际节点与位长。
    /// @thread_safety 同步独占。行内派生值必须在回退前保存。
    pub fn row<K: Arithmetic<V=V>,R>(
        &self, w: &mut K, n: usize, i: usize, read: impl FnOnce(usize) -> Result<[R;2]>,
        mut import: impl FnMut(&mut K,R) -> Result<V>,
    ) -> Result<[V;2]> {
        if i >= n { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let mut pair = read(if self.reverse { n-1-i } else { i })?;
        if self.reverse { pair.swap(0,1); }
        let [a,b] = pair;
        let mut convert = |record| {
            let t = import(w,record)?;
            let value = w.mul(t,self.scale)?;
            w.add(value,self.offset)
        };
        Ok([convert(a)?,convert(b)?])
    }
}
