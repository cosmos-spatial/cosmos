use super::{
    payload::Passage,
    result::{ContourPassage, OriginalFragmentPosition},
};
use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::EventMerge;

/// 同一顶点内的原始经过身份。内部位置由顶点和单次原始出现共同确定。
/// 顺序接头保持前后次序。开放首末即使在同一点也有不同身份。
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum PassageKey {
    Interior(usize),
    Join(usize, usize),
    OpenStart(usize),
    OpenEnd(usize),
}

impl PassageKey {
    pub(super) fn at(
        events: &EventMerge<'_, '_, '_, '_, '_>,
        vertex: usize,
        source: usize,
        incoming: bool,
    ) -> Result<Self> {
        let original = events.source(source).ok_or_else(rejected)?;
        let [start, end] = original.endpoints();
        if vertex == start {
            require(!incoming)?;
            Ok(match original.previous() {
                Some(before) => Self::Join(before, source),
                None => Self::OpenStart(source),
            })
        } else if vertex == end {
            require(incoming)?;
            Ok(match original.next() {
                Some(after) => Self::Join(source, after),
                None => Self::OpenEnd(source),
            })
        } else {
            Ok(Self::Interior(source))
        }
    }

    pub(super) fn describe(self, events: &EventMerge<'_, '_, '_, '_, '_>) -> Result<ContourPassage> {
        let position = |source| OriginalFragmentPosition::from_source(events, source);
        Ok(ContourPassage(match self {
            Self::Interior(source) => Passage::Interior(position(source)?),
            Self::Join(before, after) => Passage::Join([position(before)?, position(after)?]),
            Self::OpenStart(source) => Passage::OpenStart(position(source)?),
            Self::OpenEnd(source) => Passage::OpenEnd(position(source)?),
        }))
    }
}
