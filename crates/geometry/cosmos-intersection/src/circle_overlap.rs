//! 只用四个真实端点的有限循环分割，不插入人工极值或构造中点。
use crate::{
    ArcDirection, OverlapArc, OverlapComponent, OverlapComponents, SameCarrierOverlapCapacity,
    SameCircleArcsInput, endpoint_check,
    overlap_preflight::{invalid, observe, preflight},
    segment_order::circular,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticComparisonCapacity};
use core::cmp::Ordering;

/// 求同一真实有理圆上两条单次非整圆闭弧的普通闭支撑交。
/// 入口先取消、检查完整独占初始化工作区/H/E、ρ>0，再核四点共享二次域、同圆
/// 关联及两对端点不同。同端点不表示整圆；不同点可跨域，不做一般跨域乘法。
/// 成功为零至两个最大连通分量：孤立点或带实际圆/端点的 CCW 非零闭弧。
/// 可为两弧、弧加点或两点；跨右极值切口的一条弧不拆开，弧端点不重复报告。
/// 结果只借输入数值，工作区/容量和输入包装可立即结束；无分量枚举顺序保证。
/// 前件/短区失败为 InternalInvariantViolation；数值/容量/取消原传，Err 不交付部分结果。
/// 至多四点排序与固定次数精确有理运算，L=max(H,E)，O(L³) 时间/O(L) 工作。
/// 不构造新几何交点/坐标；域资格仍复用有理平方根检查。无近似、分配、unsafe
/// 或隐式并行；活输入只读，工作区独占且分离。
pub fn same_circle_arcs_overlap<'a, 'n, 'd>(
    input: SameCircleArcsInput<'a, 'n, 'd>,
    workspace: &mut [u32],
    capacity: &SameCarrierOverlapCapacity,
    cancel: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    observe(cancel)?;
    let circle = input.circle;
    let [a, b] = input.first;
    let [c, d] = input.second;
    preflight(
        &[circle.h, circle.k, circle.radius_squared],
        [a, b, c, d],
        workspace,
        capacity,
    )?;
    if !matches!(
        circle.radius_squared.numerator().sign(),
        IntegerSign::Positive
    ) {
        return Err(invalid());
    }
    for p in [a, b, c, d] {
        endpoint_check::check_circle(p, &circle, workspace, &capacity.comparison, cancel)?;
    }
    let result = overlap(input, workspace, &capacity.comparison, cancel)?;
    observe(cancel)?;
    Ok(result)
}

/// 四点已核实与同一圆绑定。按端点循环秩求最大连通闭支撑并拒绝退化弧。
pub(crate) fn overlap<'a, 'n, 'd>(
    input: SameCircleArcsInput<'a, 'n, 'd>,
    workspace: &mut [u32],
    comparison: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    let circle = input.circle;
    let [a, b] = input.first;
    let [c, d] = input.second;
    let points = [a, b, c, d];
    let mut order = [0usize, 1, 2, 3];
    let mut compare = |a, b| circular(a, b, circle.h, circle.k, workspace, comparison, cancel);
    // 索引插入排序保持原点身份；任何比较失败原传，不能以相等吞掉错误。
    for i in 1..4 {
        let mut j = i;
        while j > 0 && compare(points[order[j]], points[order[j - 1]])? == Ordering::Less {
            order.swap(j, j - 1);
            j -= 1;
        }
    }
    let mut unique = [order[0]; 4];
    let mut ranks = [0usize; 4];
    let mut count = 1;
    for i in 1..4 {
        if compare(points[order[i - 1]], points[order[i]])? != Ordering::Equal {
            unique[count] = order[i];
            count += 1;
        }
        ranks[order[i]] = count - 1;
    }
    if ranks[0] == ranks[1] || ranks[2] == ranks[3] {
        return Err(invalid());
    }
    let directed = |s, t, direction| match direction {
        ArcDirection::Counterclockwise => (s, t),
        ArcDirection::Clockwise => (t, s),
    };
    let first = directed(ranks[0], ranks[1], input.first_direction);
    let second = directed(ranks[2], ranks[3], input.second_direction);
    let mut gaps = [false; 4];
    let mut nodes = [false; 4];
    for i in 0..count {
        gaps[i] = open_gap(first, i) && open_gap(second, i);
        nodes[i] = (open_gap(first, i) || i == first.1) && (open_gap(second, i) || i == second.1);
    }
    let mut result = OverlapComponents::empty();
    // 每个秩至少是一条真弧的端点，该弧只覆盖其一侧开间，故公共开间不能相邻。
    // 每个公共开间连同两端已是最大弧；末秩→首秩保留为一弧，不制造切口端点。
    for i in 0..count {
        let next = (i + 1) % count;
        if gaps[i] {
            result.push(OverlapComponent::Arc(OverlapArc {
                circle,
                endpoints: [points[unique[i]], points[unique[next]]],
            }))?;
        } else if nodes[i] && !gaps[(i + count - 1) % count] {
            result.push(OverlapComponent::Point(points[unique[i]]))?;
        }
    }
    Ok(result)
}

// 开间 i 表示秩 i 到下一秩的整个 CCW 开弧；起点对应开间属于输入，终点不属于。
fn open_gap((start, end): (usize, usize), i: usize) -> bool {
    if start < end {
        start <= i && i < end
    } else {
        i >= start || i < end
    }
}
