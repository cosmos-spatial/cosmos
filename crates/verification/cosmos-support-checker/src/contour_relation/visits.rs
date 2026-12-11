use super::{
    incidence::{Incidences, outgoing_direction},
    kind::RelationScope,
    passage_key::PassageKey,
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::EventMerge;

#[derive(Clone, Copy)]
pub(super) struct Branch {
    pub(super) half: usize,
    pub(super) source: usize,
}

/// 一次真实经过，按实际遍历的入、出侧分别保存向外半边及其原始出现。
pub(super) struct Visit {
    pub(super) key: PassageKey,
    pub(super) incoming: Option<Branch>,
    pub(super) outgoing: Option<Branch>,
}

impl Visit {
    fn check_sides(&self) -> Result<()> {
        use PassageKey::{Interior, Join, OpenEnd, OpenStart};
        require(match self.key {
            Interior(_) | Join(_, _) => self.incoming.is_some() && self.outgoing.is_some(),
            OpenStart(_) => self.incoming.is_none() && self.outgoing.is_some(),
            OpenEnd(_) => self.incoming.is_some() && self.outgoing.is_none(),
        })
    }

    pub(super) fn branches(&self) -> impl Iterator<Item = Branch> {
        [self.incoming, self.outgoing].into_iter().flatten()
    }
}

/// @brief 在本顶点恢复最多两次满足选择条件的完整经过，均取自已核的实际开边。
/// @pre 入参为已检同批事件和它的完整边端索引，选择条件在整次调用保持一致。
/// @post 同一经过的入、出侧只配对一次，另一次经过可以共用顶点或单侧几何。
/// @complexity O(d+j) 次索引操作，d 为顶点出边数，j 为这些出边的来源数。固定额外空间。
pub(super) fn two_at(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    incidence: &Incidences<'_>,
    vertex: usize,
    scope: RelationScope,
    includes: impl Fn(PassageKey) -> bool,
    cancel: CancellationToken<'_>,
) -> Result<Option<[Visit; 2]>> {
    let mut visits: [Option<Visit>; 2] = [None, None];
    let mut first_contour = None;
    for half in incidence.at(vertex)? {
        observe(cancel)?;
        for (source, direction) in events.edge_sources(half / 2).ok_or_else(rejected)? {
            observe(cancel)?;
            let incoming = direction != outgoing_direction(half);
            let key = PassageKey::at(events, vertex, source, incoming)?;
            if !includes(key) {
                continue;
            }
            let contour = events.source(source).ok_or_else(rejected)?.contour();
            let [first, second] = &mut visits;
            let slot = if first.as_ref().is_none_or(|visit| visit.key == key) {
                first_contour = Some(contour);
                first
            } else if (scope == RelationScope::EntireBatch || first_contour != Some(contour))
                && second.as_ref().is_none_or(|visit| visit.key == key)
            {
                second
            } else {
                continue;
            };
            // 两个已选择经过均继续取齐两侧。跨轮廓时保留首个经过，并在整个星中查另一轮廓。
            let visit = slot.get_or_insert(Visit { key, incoming: None, outgoing: None });
            let side = if incoming { &mut visit.incoming } else { &mut visit.outgoing };
            require(side.replace(Branch { half, source }).is_none())?;
        }
    }
    for visit in visits.iter().flatten() {
        visit.check_sides()?;
    }
    Ok(match visits {
        [Some(first), Some(second)] => Some([first, second]),
        _ => None,
    })
}
