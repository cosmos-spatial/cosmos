use crate::{
    pair_scan::PairSource,
    check::{
        ExactNumbers,
        input::{pack, ordered_source, unpack},
    },
    error::{observe, overflow, rejected, require},
};
use cosmos_foundation::Result;
use cosmos_intersection::{
    ContourClosure, ContourInput, EventMerge, FragmentIntersectionPoint, PrimitiveFragment, QualifiedContours,
};
use core::cmp::Ordering::Equal;

/// 映射只取原始轮廓的位置及次序，不通过候选来源反推输入的范围。
pub(super) struct Original<'b, 'w, 'a, 'n, 'd> {
    contours: &'b [ContourInput<'a, 'n, 'd>],
    facts: Option<QualifiedContours<'b, 'a, 'n, 'd>>,
    source_map: &'w [u64],
}

impl<'b, 'w, 'a, 'n, 'd> Original<'b, 'w, 'a, 'n, 'd> {
    pub(super) fn new(
        events: &EventMerge<'b, '_, 'a, 'n, 'd>,
        source_map: &'w mut [u64],
        [h, e]: [u64; 2],
        numbers: &mut ExactNumbers<'_, '_>,
    ) -> Result<Self> {
        let contours = events.original_contours();
        let facts = events.qualified_contours();
        if let Some(facts) = facts { require(core::ptr::eq(facts.contours(), contours))?; }
        let mut first = 0usize;
        for (contour, input) in contours.iter().enumerate() {
            observe(numbers.cancel)?;
            require(!input.fragments.is_empty())?;
            let last = first
                .checked_add(input.fragments.len())
                .ok_or_else(overflow)?;
            require(last <= source_map.len())?;
            let closed = input.closure == ContourClosure::Closed;
            for (fragment, &primitive) in input.fragments.iter().enumerate() {
                observe(numbers.cancel)?;
                if facts.is_none() { numbers.predicates.validate_fragment(primitive, h, e)?; }
                let id = first + fragment;
                source_map[id] = pack(contour, fragment)?;
                let candidate = events.source(id).ok_or_else(rejected)?;
                require((candidate.contour(), candidate.fragment_index()) == (contour, fragment))?;
                let prev = if id == first {
                    closed.then_some(last - 1)
                } else {
                    Some(id - 1)
                };
                let next = if id + 1 == last {
                    closed.then_some(first)
                } else {
                    Some(id + 1)
                };
                require(candidate.previous() == prev && candidate.next() == next)?;
                let [a, b] = candidate.endpoints();
                let ends = match primitive {
                    PrimitiveFragment::Segment { endpoints, .. }
                    | PrimitiveFragment::Arc { endpoints, .. } => endpoints,
                };
                for (vertex, original) in [a, b].into_iter().zip(ends) {
                    let point = events.point(vertex).ok_or_else(rejected)?;
                    require(numbers.predicates.refined_points(
                        &point, &FragmentIntersectionPoint::Input(original),
                    )? == Equal)?;
                }
                if let Some(next) = next {
                    require(events.source(next).ok_or_else(rejected)?.endpoints()[0] == b)?;
                }
                require(candidate.direction() == ordered_source(primitive, &mut numbers.predicates)?.1)?;
            }
            first = last;
        }
        require(first == source_map.len())?;
        Ok(Self {
            contours, facts,
            source_map,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.source_map.len()
    }

    pub(super) fn pair_source(&self, source: usize) -> Result<PairSource<'a, 'n, 'd>> {
        let (c, f) = unpack(*self.source_map.get(source).ok_or_else(rejected)?);
        match self.facts {
            Some(facts) => Ok(PairSource::Qualified(facts.fragment(c, f).ok_or_else(rejected)?)),
            None => Ok(PairSource::Raw(self.contours[c].fragments[f])),
        }
    }

    pub(super) fn get(&self, source: usize) -> Result<PrimitiveFragment<'a, 'n, 'd>> {
        let (c, f) = unpack(*self.source_map.get(source).ok_or_else(rejected)?);
        Ok(self.contours[c].fragments[f])
    }
}
