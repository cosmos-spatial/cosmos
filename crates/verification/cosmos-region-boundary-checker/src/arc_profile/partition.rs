use super::{CheckedArcProfile, constraints};
use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_region_boundary::arc_profile::{Candidate, Exact, OCCURRENCES, Query, Root};

struct Ranks {
    rank: [usize; OCCURRENCES],
    values: [Root; OCCURRENCES],
    // 次数为零表示无实根，sign 此时给出全域符号。
    count: [u8; 6],
    sign: [Ordering; 6],
}

/// @brief 在原查询上核对整张图，再按已证的根序签发点和开区间。
/// @post 返回是否到达原终点。失败时上层丢弃整个尚未发布的分段。
/// @complexity 每图六次判号及至多 13 次邻根比较。固定表只在本次校验中存活。
pub(super) fn verify(
    query: Query, index: u8, c: &Candidate, work: &mut Exact<'_, '_>, result: &mut CheckedArcProfile,
) -> Result<bool> {
    constraints::verify(query, index, c)?;
    let ranks = ranks(c, work)?;
    let [first, last] = [ranks.rank[0], ranks.rank[1]];
    require(first < last)?;
    for i in first..=last {
        let at = ranks.relation(c.union, 2 * i);
        let after = (i < last).then(|| ranks.relation(c.union, 2 * i + 1));
        let root = if i == first { Root::ratio(0, 1) } else if i == last {
            c.chart.limit
        } else {
            ranks.values[i]
        };
        result.record(index, root, at, after, index > 0 && i == first)?;
    }
    Ok(c.chart.last)
}

fn ranks(c: &Candidate, work: &mut Exact<'_, '_>) -> Result<Ranks> {
    let mut pending = [None; OCCURRENCES];
    pending[0] = Some(Root::ratio(0, 1));
    pending[1] = Some(c.chart.limit);
    let mut result = Ranks {
        rank: [0; OCCURRENCES], values: [Root::ratio(0, 1); OCCURRENCES],
        count: [0; 6], sign: [Equal; 6],
    };
    for (i, &form) in c.forms.iter().enumerate() {
        let signs = work.signs(form)?;
        let id = 2 + 2 * i;
        result.sign[i] = match (signs.lead, signs.discriminant) {
            (Equal, _) if form.b == 0 => signs.constant,
            (Equal, _) => {
                result.count[i] = 1;
                pending[id] = Some(Root { form, branch: 0 });
                form.b.cmp(&0)
            }
            (sign, Less) => sign,
            (sign, _) => {
                result.count[i] = 2;
                pending[id] = Some(Root { form, branch: -1 });
                pending[id + 1] = Some(Root { form, branch: 1 });
                sign
            }
        };
    }
    let mut rank = 0;
    for (i, &id) in c.order.get(..c.len).ok_or_else(rejected)?.iter().enumerate() {
        let k = usize::from(id);
        let root = pending.get_mut(k).and_then(Option::take).ok_or_else(rejected)?;
        if i != 0 {
            match work.compare(result.values[rank], root)? {
                Greater => return Err(rejected()),
                Less => rank += 1,
                Equal => {}
            }
        }
        result.rank[k] = rank;
        result.values[rank] = root;
    }
    require(pending.iter().all(Option::is_none))?;
    Ok(result)
}

impl Ranks {
    // 偶数是根，奇数是开区间。二次式两根之间取首项反号，重根没有内部区间。
    fn relation(&self, union: bool, position: usize) -> Ordering {
        let sign = |i: usize| {
            let k = 2 + 2 * i;
            let low = 2 * self.rank[k];
            let high = 2 * self.rank[k + 1];
            let base = self.sign[i];
            match self.count[i] {
                0 => base,
                _ if position == low => Equal,
                1 => if position < low { base.reverse() } else { base },
                _ if position == high => Equal,
                _ if position > low && position < high => base.reverse(),
                _ => base,
            }
        };
        let end = sign(0).min(sign(1));
        let (a, b) = (sign(2) != Less, sign(3) != Less);
        let eligible = if union { a || b } else { a && b };
        if eligible { end.min(sign(4).max(sign(5).reverse())) } else { end }
    }
}
