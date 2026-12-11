use crate::error::{observe, overflow, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{EventMerge, SourceDirection};

const END: u64 = u64::MAX;

/// 同批全部原子边端的暂存索引。半边 2*atom+d 从开边端点 d 向外，链只跨同一顶点。
/// 头和后继各占一个索引槽。每个半边只登记一次，不改写原事件。
pub(super) struct Incidences<'w> {
    heads: &'w [u64],
    next: &'w [u64],
}

impl<'w> Incidences<'w> {
    pub(super) fn new(
        events: &EventMerge<'_, '_, '_, '_, '_>,
        storage: &'w mut [u64],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let (heads, next) = storage.split_at_mut(events.point_count());
        for head in heads.iter_mut() {
            observe(cancel)?;
            *head = END;
        }
        for (atom, pair) in next.chunks_exact_mut(2).enumerate() {
            observe(cancel)?;
            let endpoints = events.edge(atom).ok_or_else(rejected)?.endpoints();
            for (side, vertex) in endpoints.into_iter().enumerate() {
                let head = heads.get_mut(vertex).ok_or_else(rejected)?;
                let half = u64::try_from(2 * atom + side).map_err(|_| overflow())?;
                pair[side] = core::mem::replace(head, half);
            }
        }
        Ok(Self { heads, next })
    }

    pub(super) fn at(&self, vertex: usize) -> Result<impl Iterator<Item = usize> + '_> {
        let head = *self.heads.get(vertex).ok_or_else(rejected)?;
        require(head != END)?;
        // 除链尾外，所有记录均在本函数族内由实际 usize 下标转入，转回原位宽保持原值。
        Ok(core::iter::successors(Some(head), |&half| {
            let next = self.next[half as usize];
            (next != END).then_some(next)
        }).map(|half| half as usize))
    }
}

pub(super) fn outgoing_direction(half: usize) -> SourceDirection {
    if half % 2 == 0 { SourceDirection::Forward } else { SourceDirection::Reverse }
}
