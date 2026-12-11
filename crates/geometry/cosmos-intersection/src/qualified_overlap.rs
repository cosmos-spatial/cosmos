use crate::{
    OverlapComponents, PrimitiveFragment, QualifiedFragment, SameCarrierOverlapCapacity,
    SameCircleArcsInput, SupportPredicates, circle_overlap,
    fragment_interval::LineInterval, line_overlap,
    overlap_preflight::{invalid, observe}, pair_query::check_qualified_bits,
};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering::Equal;

/// 由实际资格片段求同载体重叠。先核容量及载体等价，异载体返回 `None`。
/// 结果继续只借两份原数值。无需构造新交点，零长度结果作为独立点分量返回。
/// L 为比较许可位长，O(L³) 时间及 O(L) 位独占暂存。取消及算术错误原传。
pub fn qualified_same_carrier_overlap<'a, 'n, 'd>(
    [first, second]: [QualifiedFragment<'a, 'n, 'd>; 2],
    workspace: &mut [u32], capacity: &SameCarrierOverlapCapacity, cancel: CancellationToken<'_>,
) -> Result<Option<OverlapComponents<'a, 'n, 'd>>> {
    observe(cancel)?;
    let mut predicates = SupportPredicates::new(workspace, &capacity.comparison, cancel)?;
    for fragment in [first, second] {
        check_qualified_bits(fragment, [capacity.carrier_max_bits(), capacity.endpoint_max_bits()])?;
    }
    let [first, second] = [first.fragment(), second.fragment()];
    if predicates.carriers(first.into(), second.into())? != Equal { return Ok(None); }
    use PrimitiveFragment::{Arc, Segment};
    let result = match (first, second) {
        (Segment { line, endpoints: [a, b] }, Segment { endpoints: [c, d], .. }) => {
            let first = LineInterval::new([a, b], workspace, &capacity.comparison, cancel)?;
            let second = LineInterval::new([c, d], workspace, &capacity.comparison, cancel)?;
            line_overlap::overlap(line, first, second, workspace, &capacity.comparison, cancel)?
        }
        (Arc { circle, endpoints: [a, b], direction: first_direction },
         Arc { endpoints: [c, d], direction: second_direction, .. }) => {
            circle_overlap::overlap(SameCircleArcsInput {
                circle, first: [a, b], first_direction, second: [c, d], second_direction,
            }, workspace, &capacity.comparison, cancel)?
        }
        _ => return Err(invalid()),
    };
    observe(cancel)?;
    Ok(Some(result))
}
