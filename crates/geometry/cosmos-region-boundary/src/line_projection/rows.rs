//! 同一有理帧上已核目录的借读合同。生成方只能选用来源给出的端点。
use crate::line_frame::Arithmetic;
use core::cmp::Ordering;
use cosmos_foundation::Result;

/// @pre 各行是按参数递增、两两严格分离的非空闭区间。端点可相等。
/// @post End 只标识本次借读期的原始参数，比较不改写来源。
pub trait Intervals<K>: Copy {
    type End: Copy;
    fn count(self) -> usize;
    fn row(self, index: usize) -> Result<[Self::End;2]>;
    fn compare(w: &mut K, a: Self::End, b: Self::End) -> Result<Ordering>;
}

/// @brief 距离计算附加的精确原语。方向非零，单位为纳米。
/// @pre 单对访问只借用当前行与已保留的帧、限值前缀。
/// @post 每次访问回收派生值。跨对只准保留原端点和次序，不得保留活动标量。
pub trait Metric<K: Arithmetic>: Intervals<K> {
    fn direction(self, w: &mut K) -> Result<[K::V;2]>;
    fn integer(w: &mut K, nm: u64) -> Result<K::V>;
    fn import(w: &mut K, end: Self::End) -> Result<K::V>;
    fn scoped(w: &mut K, run: impl FnOnce(&mut K) -> Result<()>) -> Result<()>;
}

/// 两个已核端点按原次序导入。结果只在当前算术区前缀内使用。
pub(super) fn width<K: Arithmetic,R: Metric<K>>(w: &mut K, [a,b]: [R::End;2]) -> Result<K::V> {
    let left = R::import(w,a)?;
    let right = R::import(w,b)?;
    w.sub(right,left)
}

/// 非零方向把参数宽度变成真实纳米长度。两类宽度查询均须先确定存在有效行。
pub(super) fn scale<K: Arithmetic,R: Metric<K>>(w: &mut K, source: R) -> Result<K::V> {
    let [x,y] = source.direction(w)?;
    let (xx,yy) = (w.mul(x,x)?,w.mul(y,y)?);
    let norm = w.add(xx,yy)?;
    w.sqrt(norm)
}
