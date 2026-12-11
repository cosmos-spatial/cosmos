//! 五个完整必需来源与四父的严格组合，仅供 const 消费。
use super::{addition_query, arithmetic::frame, rational_comparison as r};
pub(super) struct Inputs {
    pub(super) numeric: Option<u64>,
    pub(super) integer: Option<u64>,
    pub(super) rational: Option<u64>,
    pub(super) multiplication: Option<u64>,
    pub(super) observe: Option<u64>,
}
pub(super) const fn inputs() -> Inputs {
    Inputs { numeric: super::natural_representation_control_cost(),
        integer: super::integer_representation_control_cost(),
        rational: super::rational_normalization_control_cost(),
        multiplication: super::natural_multiplication_control_cost(),
        observe: addition_query::inputs().observe }
}
pub(super) const fn parents(l: &Inputs) -> [Option<u64>;4] {
    let plan = r::plan(&[l.rational,l.integer,l.multiplication]);
    let check = r::check(&[l.rational,l.integer,l.multiplication]);
    let products = r::products(&[l.multiplication,l.numeric]);
    let compare = r::compare(&[l.observe,check,l.rational,l.integer,products]);
    [plan,check,products,compare]
}
pub(super) const fn compute(l: &Inputs) -> Option<u64> {
    let p = parents(l);
    frame(&[], &[l.numeric,l.integer,l.rational,l.multiplication,l.observe,p[0],p[1],p[2],p[3]])
}
/// 完整自然表示/整数/规范化访问器/乘法/观察来源与四父的源码对象控制峰值。
/// 规范化家族只为访问器提供保守支持上界，不表示比较运行 gcd 或规范化，也非最小价。
/// 非主导未知、完整类型尺寸及乘加溢出严格传播；固定 O(1)，仅 const/inline const。
/// 无分配或运行期求价父帧，不代机器栈、ABI、平台内部成本或拥有有理结果准入。
pub const fn rational_comparison_control_cost() -> Option<u64> { compute(&inputs()) }
