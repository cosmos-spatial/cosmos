use super::{CheckedProfile, constraints};
use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_region_boundary::segment_profile::{Candidate, Exact, Factor, MAX_EVENTS, Parameter, Query};

// 两个域端及六个槽各自的最大编码数。只有两个方向槽至多一次，实际出现至多 12 个。
const IDS: usize = 14;

struct Ranks {
    rank: [usize; IDS],
    values: [Parameter; MAX_EVENTS],
}

/// @brief 由逐项证据核对全排列，再从完整根序独立导出三态分段。
/// @post 仅在本次输入上签发。漏根、重复出现、顺序错误和非法编号均拒绝。
/// @complexity K≤12。至多 K−1 次邻根比较及 O(6K) 次秩比较，无额外申请。
pub(super) fn verify(
    query: Query, candidate: &Candidate, work: &mut Exact<'_, '_>,
) -> Result<CheckedProfile> {
    constraints::check(query, candidate, work)?;
    let ordered = ranks(candidate, work)?;
    let [first, last] = [ordered.rank[0], ordered.rank[1]];
    require(first < last)?;
    let mut result = CheckedProfile::empty(query);
    for i in first..=last {
        let at = relation(candidate, &ordered.rank, 2 * i);
        let after = (i < last).then(|| relation(candidate, &ordered.rank, 2 * i + 1));
        // 内部特征切换并不要求输出边界。只有点和两侧都相同才可消去。
        if i != first && after == Some(at) && relation(candidate, &ordered.rank, 2 * i - 1) == at {
            continue;
        }
        let t = if i == first {
            Parameter::ratio(0, 1)
        } else if i == last {
            Parameter::ratio(1, 1)
        } else {
            ordered.values[i]
        };
        result.push(t, at, after)?;
    }
    Ok(result)
}

fn ranks(candidate: &Candidate, work: &mut Exact<'_, '_>) -> Result<Ranks> {
    let mut pending = [None; IDS];
    pending[0] = Some(Parameter::ratio(0, 1));
    pending[1] = Some(Parameter::ratio(1, 1));
    for (&factor, pair) in candidate.factors.iter().zip(pending[2..].chunks_exact_mut(2)) {
        match factor {
            Factor::Constant(_) => {}
            Factor::Linear { root, .. } => pair[0] = Some(root),
            Factor::Convex { n, d, square } => {
                pair[0] = Some(Parameter { n, d, square, branch: -1 });
                pair[1] = Some(Parameter { n, d, square, branch: 1 });
            }
        }
    }

    let mut result = Ranks { rank: [0; IDS], values: [Parameter::ratio(0, 1); MAX_EVENTS] };
    let ids = candidate.order.get(..candidate.len).ok_or_else(rejected)?;
    let mut current = 0;
    for (i, &id) in ids.iter().enumerate() {
        let k = usize::from(id);
        // 一个出现只能被取走一次，同值的另一个出现仍须单独核销。
        let value = pending.get_mut(k).and_then(Option::take).ok_or_else(rejected)?;
        if i != 0 {
            match work.compare(result.values[current], value)? {
                Greater => return Err(rejected()),
                Less => current += 1,
                Equal => {}
            }
        }
        result.rank[k] = current;
        result.values[current] = value;
    }
    require(pending.iter().all(Option::is_none))?;
    Ok(result)
}

// 2i 表示第 i 个根，2i+1 表示紧接它的开区间。此处的整数只表达顺序，不近似 t。
fn relation(candidate: &Candidate, ranks: &[usize; IDS], position: usize) -> Ordering {
    let sign = |i: usize| {
        let k = 2 + 2 * i;
        let side = position.cmp(&(2 * ranks[k]));
        match candidate.factors[i] {
            Factor::Constant(value) => value,
            Factor::Linear { rising, .. } => if rising { side } else { side.reverse() },
            Factor::Convex { .. } => side.reverse().max(position.cmp(&(2 * ranks[k + 1]))),
        }
    };
    let endpoints = sign(0).min(sign(1));
    let (a, b) = (sign(2) != Less, sign(3) != Less);
    let eligible = if candidate.union { a || b } else { a && b };
    if eligible { endpoints.min(sign(4).max(sign(5).reverse())) } else { endpoints }
}
