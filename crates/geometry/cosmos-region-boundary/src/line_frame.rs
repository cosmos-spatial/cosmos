//! 由同一活动算术区提供有理帧、真边和精确原语。逐片调用之间不保留标量。
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;

/// 规范的有理锚、非零方向及其模平方。三个量位于同一活动算术区。
#[derive(Clone,Copy)]
pub struct Frame<V> {
    pub origin: [V;2],
    pub d: [V;2],
    pub norm: V,
}

/// 有向真边。直线参数为 ax+by=c 的 [a,b,c]，圆为 [圆心 x, 圆心 y, 半径平方]。
#[derive(Clone,Copy)]
pub struct Piece<V> {
    pub ends: [[V;2];2],
    pub coefficients: [V;3],
    pub arc: Option<ArcDirection>,
}

/// @brief 在调用者提供的精确工作区内构造、比较活动标量。
/// @pre 运算数同域，除数非零。sqrt 取非负支。不得跨片使用临时值。
/// @post 失败由调用方终止当前候选，禁止以近似结果继续判断。
pub trait Arithmetic {
    type V: Copy;
    fn add(&mut self, a: Self::V, b: Self::V) -> Result<Self::V>;
    fn sub(&mut self, a: Self::V, b: Self::V) -> Result<Self::V>;
    fn mul(&mut self, a: Self::V, b: Self::V) -> Result<Self::V>;
    fn div(&mut self, a: Self::V, b: Self::V) -> Result<Self::V>;
    fn sqrt(&mut self, a: Self::V) -> Result<Self::V>;
    fn sign(&mut self, a: Self::V) -> Result<Ordering>;
    fn compare(&mut self, a: Self::V, b: Self::V) -> Result<Ordering>;
}

pub(crate) fn offset<K: Arithmetic>(w: &mut K, f: Frame<K::V>, [x,y]: [K::V;2]) -> Result<[K::V;2]> {
    Ok([w.sub(x,f.origin[0])?,w.sub(y,f.origin[1])?])
}

/// (P−O)·d/|d|²。两向量按各入口原有的乘数顺序传入，保留端点表达式的子节点次序。
pub(crate) fn parameter<K: Arithmetic>(
    w: &mut K, [x,y]: [K::V;2], [u,v]: [K::V;2], norm: K::V,
) -> Result<K::V> {
    let [a,b] = [w.mul(x,u)?, w.mul(y,v)?];
    let dot = w.add(a,b)?;
    w.div(dot,norm)
}
