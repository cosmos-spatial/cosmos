use crate::{
    ExactPoint, RationalCircleInput,
    construction::point,
    event_merge::compare::Comparison,
    rational_steps::{constant, root},
    segment_workspace::comparison,
    storage::slots,
};
use cosmos_foundation::Result;
use cosmos_numeric::{IntegerSign, QuadraticWorkspace, RationalSlot};

/// @brief 用既有精确构造路径交付圆的 [L,R] 中被请求的点，仅借独立幅值。
/// @pre ρ>0，分量位长 ≤H；每个提供的输出占 8ℓ(2H+1) 字，比较工作区已预检。
/// @post x 为 h±√ρ 且有理平方已归约，y 精确等于 k。任一步失败原传。
/// 常数次有理运算，时间 O(L³)、独占工作 O(L) 位，L 为比较许可的位长。
pub(crate) fn construct<'o>(
    circle: RationalCircleInput<'_, '_, '_>,
    output: [Option<&'o mut [u32]>; 2],
    words: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<[Option<ExactPoint<'o>>; 2]> {
    let QuadraticWorkspace { comparisons: [mut root_slot, ..], mut arithmetic } =
        comparison(cmp.workspace, cmp.capacity);
    let (mut numerator, mut denominator) = ([0], [0]);
    let zero = constant(
        0,
        RationalSlot { numerator: &mut numerator, denominator: &mut denominator },
        &mut arithmetic,
        cmp.cancel,
    )?;
    let radius = root(circle.radius_squared, &mut root_slot, &mut arithmetic, cmp.cancel)?;
    let [left, right] = output;
    let mut build = |positive, output| {
        point(
            circle.h, circle.k, circle.radius_squared, &zero, radius.as_ref(), Some(&zero),
            IntegerSign::Positive, IntegerSign::Zero, positive, slots(output, words), &zero,
            &mut arithmetic, cmp.cancel,
        )
    };
    Ok([
        left.map(|output| build(false, output)).transpose()?,
        right.map(|output| build(true, output)).transpose()?,
    ])
}
