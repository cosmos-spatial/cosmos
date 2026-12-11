//! 真实闭片段对的资格核验、载体分派和普通交集查询。
use crate::{
    CandidatePoints, FragmentIntersection, FragmentPairCapacity, PointInput, PrimitiveFragment, QualifiedFragment,
    RationalCircleInput, RationalLineInput, SameCircleArcsInput, circle_overlap, circle_pair,
    endpoint_check,
    fragment_interval::{ArcInterval, LineInterval, filter},
    line_circle_candidates, line_overlap, line_pair,
    overlap_preflight::{bits, check_endpoint_bits, invalid, observe},
    pair_construction::PairConstruction,
    pair_input::line_circle,
    segment_order::scalar,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticComparisonCapacity, QuadraticRef, RationalRef};
use core::cmp::Ordering;

/// 返回同一坐标合同内两个闭片段普通交集的全部最大连通分量。
/// `workspace` 和 `output` 分别按 `capacity` 的工作、输出布局预备，均完整初始化、
/// 相互独占并与输入分离。H/E 及配对类别须匹配。先观察取消，核实两真实载体和四点的
/// 二次域、关联与各对端点非退化，随后才可成功返回，含平行、同心或区间相斥的空集。
/// 返回零至两个不同的点、非零线段或 CCW 非零圆弧分量，无顺序保证。结果的构造点
/// 只借 `output`，同载体分量只借原始端点及载体，可消费结果解除另一部分借用。
/// 工作区可立即复用，输入与输出均保持精确值。非法前件为 InternalInvariantViolation，
/// 数值和取消错误原传。失败不交付部分分量，临时区与输出区可随调用结束复用。
/// 对原输入分量位数 L=max(H,E)，固定次数精确运算，O(L³) 时间/O(L) 位幅值存储；
/// 无动态分配、近似和共享可写状态，同一缓冲一次由一个调用独占。
pub fn fragment_pair_intersection<'o, 'a, 'n, 'd>(
    first: PrimitiveFragment<'a, 'n, 'd>,
    second: PrimitiveFragment<'a, 'n, 'd>,
    workspace: &mut [u32],
    output: &'o mut [u32],
    capacity: &FragmentPairCapacity,
    cancel: CancellationToken<'_>,
) -> Result<FragmentIntersection<'o, 'a, 'n, 'd>> {
    intersect(first, second, workspace, output, capacity, cancel, true)
}

/// 与公开裸片入口共享精确求交内核，继承两片各自已有的资格。
/// 当前容量若比既有许可窄，只对本次实际分量重新核位宽。短区、配对类别及取消仍显式检查。
/// 成功结果只借真实原片或原查询输出，无动态分配。复杂度沿用裸片入口。
pub fn qualified_fragment_pair_intersection<'o, 'a, 'n, 'd>(
    first: QualifiedFragment<'a, 'n, 'd>, second: QualifiedFragment<'a, 'n, 'd>,
    workspace: &mut [u32], output: &'o mut [u32], capacity: &FragmentPairCapacity,
    cancel: CancellationToken<'_>,
) -> Result<FragmentIntersection<'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    if workspace.len() < capacity.workspace_layout().capacity()
        || output.len() < capacity.output_layout().capacity()
    {
        return Err(invalid());
    }
    for fragment in [first, second] {
        check_qualified_bits(fragment, [capacity.h, capacity.e])?;
    }
    intersect(first.fragment(), second.fragment(), workspace, output, capacity, cancel, false)
}

/// 容量较原资格许可窄时只重核实际分量位宽。不变的几何资格仍有效。
pub(crate) fn check_qualified_bits(fragment: QualifiedFragment<'_, '_, '_>, [h, e]: [u64; 2]) -> Result<()> {
    if !fragment.allows([h, e]) {
        check_endpoint_bits(preflight_fragment(fragment.fragment(), h)?, e)?;
    }
    Ok(())
}

fn intersect<'o, 'a, 'n, 'd>(
    first: PrimitiveFragment<'a, 'n, 'd>, second: PrimitiveFragment<'a, 'n, 'd>,
    workspace: &mut [u32], output: &'o mut [u32], capacity: &FragmentPairCapacity,
    cancel: CancellationToken<'_>, check_raw_fragments: bool,
) -> Result<FragmentIntersection<'o, 'a, 'n, 'd>> {
    use PairConstruction::{Circles, Lines, Mixed};
    use PrimitiveFragment::{Arc, Segment};

    observe(cancel)?;
    if workspace.len() < capacity.workspace_layout().capacity()
        || output.len() < capacity.output_layout().capacity()
    {
        return Err(invalid());
    }
    if check_raw_fragments {
        let [a, b] = preflight_fragment(first, capacity.h)?;
        let [c, d] = preflight_fragment(second, capacity.h)?;
        check_endpoint_bits([a, b, c, d], capacity.e)?;
    }
    let qualification = &capacity.qualification;
    let filtering = &capacity.filtering;

    let result = match (first, second, &capacity.construction) {
        (
            Segment {
                line: l1,
                endpoints: e1,
            },
            Segment {
                line: l2,
                endpoints: e2,
            },
            Lines(plan),
        ) => {
            if check_raw_fragments {
                check_line(l1, e1, workspace, qualification, cancel)?;
                check_line(l2, e2, workspace, qualification, cancel)?;
            }
            let s1 = LineInterval::new(e1, workspace, qualification, cancel)?;
            let s2 = LineInterval::new(e2, workspace, qualification, cancel)?;
            match line_pair::intersect(l1, l2, workspace, output, plan, cancel)? {
                None => FragmentIntersection::overlap(line_overlap::overlap(
                    l1,
                    s1,
                    s2,
                    workspace,
                    qualification,
                    cancel,
                )?),
                Some(points) => FragmentIntersection::points(filter(
                    points,
                    workspace,
                    filtering,
                    cancel,
                    |p, w| {
                        Ok(s1.contains(p, w, filtering, cancel)?
                            && s2.contains(p, w, filtering, cancel)?)
                    },
                )?),
            }
        }
        (
            Segment {
                line,
                endpoints: se,
            },
            Arc {
                circle,
                endpoints: ae,
                direction,
            },
            Mixed(plan),
        )
        | (
            Arc {
                circle,
                endpoints: ae,
                direction,
            },
            Segment {
                line,
                endpoints: se,
            },
            Mixed(plan),
        ) => {
            if check_raw_fragments {
                check_line(line, se, workspace, qualification, cancel)?;
                check_circle(circle, ae, workspace, qualification, cancel)?;
            }
            let segment = LineInterval::new(se, workspace, qualification, cancel)?;
            let arc = ArcInterval::new(ae, circle, direction, workspace, qualification, cancel)?;
            let points =
                line_circle_candidates(line_circle(line, circle), workspace, output, plan, cancel)?;
            FragmentIntersection::points(filter(points, workspace, filtering, cancel, |p, w| {
                Ok(segment.contains(p, w, filtering, cancel)?
                    && arc.contains(p, w, filtering, cancel)?)
            })?)
        }
        (
            Arc {
                circle: c1,
                endpoints: e1,
                direction: d1,
            },
            Arc {
                circle: c2,
                endpoints: e2,
                direction: d2,
            },
            Circles(plan),
        ) => {
            if check_raw_fragments {
                check_circle(c1, e1, workspace, qualification, cancel)?;
                check_circle(c2, e2, workspace, qualification, cancel)?;
            }
            let arcs = [
                ArcInterval::new(e1, c1, d1, workspace, qualification, cancel)?,
                ArcInterval::new(e2, c2, d2, workspace, qualification, cancel)?,
            ];
            if equal_rational(c1.h, c2.h, workspace, qualification, cancel)?
                && equal_rational(c1.k, c2.k, workspace, qualification, cancel)?
            {
                if equal_rational(
                    c1.radius_squared,
                    c2.radius_squared,
                    workspace,
                    qualification,
                    cancel,
                )? {
                    FragmentIntersection::overlap(circle_overlap::overlap(
                        SameCircleArcsInput {
                            circle: c1,
                            first: e1,
                            first_direction: d1,
                            second: e2,
                            second_direction: d2,
                        },
                        workspace,
                        qualification,
                        cancel,
                    )?)
                } else {
                    FragmentIntersection::points(CandidatePoints {
                        points: crate::candidate_kind::CandidateKind::Empty,
                    })
                }
            } else {
                let points = circle_pair::intersect(c1, c2, workspace, output, plan, cancel)?;
                FragmentIntersection::points(filter(
                    points,
                    workspace,
                    filtering,
                    cancel,
                    |p, w| {
                        Ok(arcs[0].contains(p, w, filtering, cancel)?
                            && arcs[1].contains(p, w, filtering, cancel)?)
                    },
                )?)
            }
        }
        _ => return Err(invalid()),
    };
    observe(cancel)?;
    Ok(result)
}

/// 返回两个闭支撑是否有公共点，含孤立接触点。单块 `workspace` 按
/// `predicate_workspace_layout` 预备并独占，内部包含临时构造结果。
/// 复用完整交集的资格、错误、精度及复杂度合同。成功为真当且仅当完整结果非空；
/// 失败保持 `Err`，计算结束后整块工作区可立即复用。
pub fn fragments_intersect(
    first: PrimitiveFragment<'_, '_, '_>,
    second: PrimitiveFragment<'_, '_, '_>,
    workspace: &mut [u32],
    capacity: &FragmentPairCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    if workspace.len() < capacity.predicate_workspace_layout().capacity() {
        return Err(invalid());
    }
    let (work, output) = workspace.split_at_mut(capacity.workspace_layout().capacity());
    Ok(!fragment_pair_intersection(first, second, work, output, capacity, cancel)?.is_empty())
}

pub(crate) fn validate_fragment(
    fragment: PrimitiveFragment<'_, '_, '_>,
    h: u64,
    e: u64,
    workspace: &mut [u32],
    qualification: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let endpoints = preflight_fragment(fragment, h)?;
    check_endpoint_bits(endpoints, e)?;
    match fragment {
        PrimitiveFragment::Segment { line, .. } => {
            check_line(line, endpoints, workspace, qualification, cancel)?;
            LineInterval::new(endpoints, workspace, qualification, cancel)?;
        }
        PrimitiveFragment::Arc { circle, direction, .. } => {
            check_circle(circle, endpoints, workspace, qualification, cancel)?;
            ArcInterval::new(endpoints, circle, direction, workspace, qualification, cancel)?;
        }
    }
    Ok(())
}

fn preflight_fragment<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>,
    h: u64,
) -> Result<[PointInput<'a, 'n, 'd>; 2]> {
    let (coefficients, endpoints, valid) = match fragment {
        PrimitiveFragment::Segment { line, endpoints } => (
            [line.a, line.b, line.c],
            endpoints,
            !matches!(line.a.numerator().sign(), IntegerSign::Zero)
                || !matches!(line.b.numerator().sign(), IntegerSign::Zero),
        ),
        PrimitiveFragment::Arc {
            circle, endpoints, ..
        } => (
            [circle.h, circle.k, circle.radius_squared],
            endpoints,
            matches!(
                circle.radius_squared.numerator().sign(),
                IntegerSign::Positive
            ),
        ),
    };
    if !valid || coefficients.into_iter().any(|value| bits(value) > h) {
        return Err(invalid());
    }
    Ok(endpoints)
}

fn check_line(
    line: RationalLineInput<'_, '_, '_>,
    endpoints: [PointInput<'_, '_, '_>; 2],
    workspace: &mut [u32],
    qualification: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for point in endpoints {
        endpoint_check::check_line(point, &line, workspace, qualification, cancel)?;
    }
    Ok(())
}

fn check_circle(
    circle: RationalCircleInput<'_, '_, '_>,
    endpoints: [PointInput<'_, '_, '_>; 2],
    workspace: &mut [u32],
    qualification: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for point in endpoints {
        endpoint_check::check_circle(point, &circle, workspace, qualification, cancel)?;
    }
    Ok(())
}

fn equal_rational(
    a: &RationalRef<'_, '_>,
    b: &RationalRef<'_, '_>,
    workspace: &mut [u32],
    qualification: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    Ok(scalar(
        &QuadraticRef::rational(a),
        &QuadraticRef::rational(b),
        workspace,
        qualification,
        cancel,
    )? == Ordering::Equal)
}
