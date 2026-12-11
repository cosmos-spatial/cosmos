//! 异心圆的精确根轴；构造出的点同时满足两个原圆的方程。
use crate::{
    CandidatePoints, RationalCircleInput, RationalLineInput, line_circle_candidates,
    pair_capacity::{CirclePairCapacity, plan_circles},
    pair_construction::PairConstruction,
    pair_input::line_circle,
    rational_steps::{calculate, put},
    storage::{chunks, slots, work},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    RationalRef, RationalSlot, RationalWorkspace, add_rational, mul_rational, sub_rational,
};
use core::num::NonZeroU64;

/// 已初始化且相互独占的圆周横交工作区和点输出区布局。
pub struct CircleCrossingCapacity {
    bits: u64,
    plan: CirclePairCapacity,
    workspace: BufferLayout<u32>,
    output: BufferLayout<u32>,
}

impl CircleCrossingCapacity {
    /// 复用圆圆根轴与线圆求交的同一幅值布局，不包含闭弧端点筛选。
    /// `axis` 可选覆盖两原圆及规范根轴三分量的较紧位界。O(1)，无动态申请。
    pub fn new(bits: u64, axis: Option<NonZeroU64>) -> Result<Self> {
        let (PairConstruction::Circles(plan), _, workspace, output) = plan_circles(bits, axis)? else {
            return Err(crate::overlap_preflight::invalid());
        };
        Ok(Self {
            bits, plan, workspace: BufferLayout::for_capacity(workspace as u64)?,
            output: BufferLayout::for_capacity(output as u64)?,
        })
    }

    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace }
    pub fn output_layout(&self) -> BufferLayout<u32> { self.output }
}

/// @brief 返回异心横交圆的两点，按有向圆心连线的左、右两侧解释。
/// @pre 输入圆周严格横交。两缓冲按容量布局初始化且相互独占。载体只借规范有理数。
/// @post 第一根沿根轴方向 (B,−A) 的反向产生，二次项严格非零，因此位于左侧。
/// 成功仅借输出区。非双根、载体或缓冲前件不合时报错。
/// @complexity 固定次数多字有理运算，L 为原载体位长，O(L³) 时间、O(L) 位工作和结果。
pub fn ordered_circle_crossings<'o>(
    [first, second]: [RationalCircleInput<'_, '_, '_>; 2],
    work: &mut [u32], output: &'o mut [u32], capacity: &CircleCrossingCapacity, cancel: CancellationToken<'_>,
) -> Result<CandidatePoints<'o>> {
    use crate::overlap_preflight::{bits, invalid, observe};
    use cosmos_numeric::IntegerSign;
    observe(cancel)?;
    if work.len() < capacity.workspace.capacity() || output.len() < capacity.output.capacity()
        || [first, second].iter().any(|circle| {
            !matches!(circle.radius_squared.numerator().sign(), IntegerSign::Positive)
                || [circle.h, circle.k, circle.radius_squared].into_iter().any(|value| bits(value) > capacity.bits)
        })
    {
        return Err(invalid());
    }
    let points = intersect(first, second, work, output, &capacity.plan, cancel)?;
    if points.len() != 2 {
        return Err(Error::new(ErrorCode::CandidateRejected));
    }
    Ok(points)
}

/// 两个已核实正半径、不同圆心的圆的全部载体交。形成轴时的暂存可在调用
/// `line_circle_candidates` 前复用，根轴三分量活至载体求交结束。结果只借独立输出。
/// 固定次精确有理运算，H 为原载体分量位数，O(H³) 时间、O(H) 位幅值存储。
pub(crate) fn intersect<'o>(
    first: RationalCircleInput<'_, '_, '_>,
    second: RationalCircleInput<'_, '_, '_>,
    workspace: &mut [u32],
    output: &'o mut [u32],
    capacity: &CirclePairCapacity,
    cancel: CancellationToken<'_>,
) -> Result<CandidatePoints<'o>> {
    let (axis, scratch) = workspace.split_at_mut(capacity.axis_storage_words);
    let [a, b, c] = slots::<3>(axis, capacity.axis_words);
    let [a, b, c] = {
        let (slots_area, arithmetic) = scratch.split_at_mut(10 * capacity.axis_words);
        let [mut q1, mut q2, mut t0, mut t1, mut t2] = slots::<5>(slots_area, capacity.axis_words);
        let mut arithmetic = work(chunks::<8>(arithmetic, capacity.arithmetic_words));
        let dx = calculate(
            sub_rational,
            second.h,
            first.h,
            &mut t0,
            &mut arithmetic,
            cancel,
        )?;
        let a = put(add_rational, &dx, &dx, a, &mut arithmetic, cancel)?;
        let dy = calculate(
            sub_rational,
            second.k,
            first.k,
            &mut t0,
            &mut arithmetic,
            cancel,
        )?;
        let b = put(add_rational, &dy, &dy, b, &mut arithmetic, cancel)?;
        let mut temporary = [&mut t0, &mut t1, &mut t2];
        let q1 = constant_term(first, &mut q1, &mut temporary, &mut arithmetic, cancel)?;
        let q2 = constant_term(second, &mut q2, &mut temporary, &mut arithmetic, cancel)?;
        // 两圆展开式作差，x²+y² 消去。异心保证 (a,b) 非零；与第一圆联立得到的
        // 任何实根自动满足第二圆，但弧区间仍必须按各自圆心独立筛选。
        let c = put(sub_rational, &q1, &q2, c, &mut arithmetic, cancel)?;
        [a, b, c]
    };
    let axis = RationalLineInput {
        a: &a,
        b: &b,
        c: &c,
    };
    line_circle_candidates(
        line_circle(axis, first),
        scratch,
        output,
        &capacity.carrier,
        cancel,
    )
}

fn constant_term<'s>(
    circle: RationalCircleInput<'_, '_, '_>,
    slot: &'s mut RationalSlot<'_>,
    [h2, k2, sum]: &mut [&mut RationalSlot<'_>; 3],
    arithmetic: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let h2 = calculate(mul_rational, circle.h, circle.h, h2, arithmetic, cancel)?;
    let k2 = calculate(mul_rational, circle.k, circle.k, k2, arithmetic, cancel)?;
    let sum = calculate(add_rational, &h2, &k2, sum, arithmetic, cancel)?;
    calculate(
        sub_rational,
        &sum,
        circle.radius_squared,
        slot,
        arithmetic,
        cancel,
    )
}
