//! 已验证同线非零闭线段的普通支撑交。
use crate::{
    OverlapComponent, OverlapComponents, OverlapSegment, SameCarrierOverlapCapacity,
    SameLineSegmentsInput, endpoint_check,
    fragment_interval::LineInterval,
    overlap_preflight::{invalid, observe, preflight},
    segment_order::lexical,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticComparisonCapacity};
use core::cmp::Ordering;

/// 求同一真实有理直线上两个非零闭线段的全部最大连通普通交分量。
/// 输入须同单位/坐标系；入口先取消、检查完整已初始化独占工作区与 H/E，再核
/// 载体非零、四点共享域/关联和两对端点不同，空交路径也不跳过前件。
/// 返回空、孤立点或非零闭线段；结果只借原始端点/载体，不借工作区或容量。
/// 端点按字典序规范，原来源方向不影响支撑；无近似或隐式网格量化。
/// 非法前件/短区为 InternalInvariantViolation；取消和数值错误原传，失败无部分结果。
/// L=max(H,E)，固定次精确运算/比较，保守 O(L³) 时间/O(L) 独占工作。
/// 无分配、unsafe、全局状态或隐式并行；工作区必须与活输入分离且一次独占。
pub fn same_line_segments_overlap<'a, 'n, 'd>(
    input: SameLineSegmentsInput<'a, 'n, 'd>,
    workspace: &mut [u32],
    capacity: &SameCarrierOverlapCapacity,
    cancel: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    observe(cancel)?;
    let line = input.line;
    let [a, b] = input.first;
    let [c, d] = input.second;
    preflight(&[line.a, line.b, line.c], [a, b, c, d], workspace, capacity)?;
    if matches!(line.a.numerator().sign(), IntegerSign::Zero)
        && matches!(line.b.numerator().sign(), IntegerSign::Zero)
    {
        return Err(invalid());
    }
    for p in [a, b, c, d] {
        endpoint_check::check_line(p, &line, workspace, &capacity.comparison, cancel)?;
    }
    let first = LineInterval::new([a, b], workspace, &capacity.comparison, cancel)?;
    let second = LineInterval::new([c, d], workspace, &capacity.comparison, cancel)?;
    let result = overlap(line, first, second, workspace, &capacity.comparison, cancel)?;
    observe(cancel)?;
    Ok(result)
}

/// 已核实两区间共线且非零。截取公共闭区间，返回输入的端点和载体借用。
pub(crate) fn overlap<'a, 'n, 'd>(
    line: crate::RationalLineInput<'a, 'n, 'd>,
    LineInterval { lo: a, hi: b }: LineInterval<'a, 'n, 'd>,
    LineInterval { lo: c, hi: d }: LineInterval<'a, 'n, 'd>,
    workspace: &mut [u32],
    comparison: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    let mut compare = |a, b| lexical(a, b, workspace, comparison, cancel);
    let lo = if compare(a, c)? == Ordering::Less {
        c
    } else {
        a
    };
    let hi = if compare(b, d)? == Ordering::Greater {
        d
    } else {
        b
    };
    let mut result = OverlapComponents::empty();
    match compare(lo, hi)? {
        Ordering::Less => result.push(OverlapComponent::Segment(OverlapSegment {
            line,
            endpoints: [lo, hi],
        }))?,
        Ordering::Equal => result.push(OverlapComponent::Point(lo))?,
        Ordering::Greater => (),
    }
    Ok(result)
}
