//! 实际来源的严格最大值；只供 const 消费，不复制下层私有公式。
use super::{
    addition_query, arithmetic::frame, division_query, gcd_query, integer_query,
    rational_normalization as r,
};
pub(super) struct Inputs {
    pub(super) numeric: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) bit: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) capacity: Option<u64>,
    pub(super) max: Option<u64>,
    pub(super) limb: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) limbs: Option<u64>,
    pub(super) integer: Option<u64>,
    pub(super) division: Option<u64>,
    pub(super) gcd: Option<u64>,
    pub(super) copy: Option<u64>,
    pub(super) prefix: Option<u64>,
}
pub(super) const fn inputs() -> Inputs {
    let old = addition_query::inputs();
    let gcd_parents = gcd_query::parents(&gcd_query::inputs());
    Inputs {
        numeric: old.numeric,
        error: old.error,
        bit: old.bit,
        binary: old.binary,
        capacity: old.capacity,
        max: old.max,
        limb: old.limb,
        len: old.len,
        observe: old.observe,
        limbs: old.limbs,
        integer: integer_query::integer_representation_control_cost(),
        division: division_query::natural_division_control_cost(),
        gcd: gcd_query::natural_gcd_control_cost(),
        copy: gcd_parents[4],
        prefix: gcd_parents[5],
    }
}
pub(super) const fn parents(l: &Inputs) -> [Option<u64>; 8] {
    let num = r::numerator(&[]);
    let den = r::denominator(&[]);
    let bits = r::bits(&[l.integer, l.bit, l.binary, l.error]);
    let plan = r::plan(&[bits, l.capacity]);
    let check = r::check(&[bits, l.max, l.limb, l.len, l.error]);
    let exact = r::exact(&[l.division, l.limbs, l.len, l.error]);
    let copied = r::copy_normalized(&[l.copy, l.prefix, l.max, l.integer]);
    let normalize = r::normalize(&[
        l.observe, check, l.integer, l.gcd, l.limbs, l.len, exact, l.error, copied,
    ]);
    [num, den, bits, plan, check, exact, normalize, copied]
}
pub(super) const fn compute(l: &Inputs) -> Option<u64> {
    let p = parents(l);
    frame(
        &[],
        &[
            l.numeric, l.integer, l.division, l.gcd, p[0], p[1], p[3], p[6],
        ],
    )
}
/// 完整有理规范化、整数/gcd/商余及自然表示的源码对象控制峰值。
/// 完整类型尺寸、乘加和非主导未知均严格传播；快速复制和通用路径均计量。
/// 固定O(1)时间/空间，只供const，无分配，不代机器栈、ABI或拥有结果资源准入。
pub const fn rational_normalization_control_cost() -> Option<u64> {
    compute(&inputs())
}
