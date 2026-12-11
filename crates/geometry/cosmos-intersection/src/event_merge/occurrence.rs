use super::{
    capacity::{EventMergeCapacity, overflow},
    contour_closure::ContourClosure,
    input::{ContourInput, EventCandidatePair, is_arc},
    order::fragment,
    point::EventPointSlot,
    storage::{EventCutSlot, EventSource},
};
use crate::{
    PrimitiveFragment, QualifiedContours, qualified_fragment_pair_intersection,
    candidate_kind::CandidateKind,
    fragment_pair_intersection,
    overlap_preflight::{invalid, observe},
    pair_component::FragmentIntersectionStorage,
    pair_query::validate_fragment,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::mem::take;

pub(super) fn validate_sources(
    contours: &[ContourInput<'_, '_, '_>],
    original: Option<&QualifiedContours<'_, '_, '_, '_>>,
    sources: &mut [EventSource],
    workspace: &mut [u32],
    capacity: &EventMergeCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut base = 0usize;
    let qualification = capacity.qualification()?;
    for (contour, input) in contours.iter().enumerate() {
        observe(cancel)?;
        let count = input.fragments.len();
        if count == 0 {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let end = base.checked_add(count).ok_or_else(overflow)?;
        let members = sources.get_mut(base..end).ok_or_else(invalid)?;
        let closed = input.closure == ContourClosure::Closed;
        for (fragment, (source, primitive)) in members.iter_mut().zip(input.fragments).enumerate() {
            observe(cancel)?;
            if original.is_none() {
                validate_fragment(*primitive, capacity.h, capacity.e, workspace, qualification, cancel)?;
            }
            let index = base + fragment;
            *source = EventSource {
                contour,
                fragment,
                previous: if fragment > 0 {
                    Some(index - 1)
                } else {
                    closed.then_some(end - 1)
                },
                next: if index + 1 < end {
                    Some(index + 1)
                } else {
                    closed.then_some(base)
                },
                ..EventSource::default()
            };
        }
        base = end;
    }
    if base != sources.len() {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_pairs(
    pairs: &[EventCandidatePair],
    source_count: usize,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for &[first, second] in pairs {
        observe(cancel)?;
        if first == second || first >= source_count || second >= source_count {
            return Err(invalid());
        }
    }
    Ok(())
}

/// 同载体的端点已完整登记；其它载体只消费本次以两个实际输入索引求出的交点。
/// 每点将自己的原始点槽索引同时登记到两载体；构造视图只借各对不重叠的幅值片。
pub(super) fn collect<'o, 'a, 'n, 'd>(
    contours: &[ContourInput<'a, 'n, 'd>],
    original: Option<&QualifiedContours<'_, 'a, 'n, 'd>>,
    sources: &[EventSource],
    pairs: &[EventCandidatePair],
    points: &mut [EventPointSlot<'o, 'a, 'n, 'd>],
    cuts: &mut [EventCutSlot],
    workspace: &mut [u32],
    mut amplitudes: &'o mut [u32],
    capacity: &EventMergeCapacity,
    cancel: CancellationToken<'_>,
) -> Result<(usize, usize)> {
    let mut point_count = 0;
    let mut cut_count = 0;
    for source in sources {
        observe(cancel)?;
        let endpoints = match fragment(contours, source) {
            PrimitiveFragment::Segment { endpoints, .. }
            | PrimitiveFragment::Arc { endpoints, .. } => endpoints,
        };
        for point in endpoints {
            points[point_count] = EventPointSlot::original(point);
            cuts[cut_count] = new_cut(source.carrier, point_count);
            point_count += 1;
            cut_count += 1;
        }
    }

    for &[first, second] in pairs {
        observe(cancel)?;
        let l = &sources[first];
        let r = &sources[second];
        if l.carrier == r.carrier {
            continue;
        }
        let left = fragment(contours, l);
        let right = fragment(contours, r);
        let pair_capacity = capacity.pair(is_arc(left), is_arc(right))?;
        let words = pair_capacity.output_layout().capacity();
        let (slot, rest) = take(&mut amplitudes)
            .split_at_mut_checked(words)
            .ok_or_else(overflow)?;
        amplitudes = rest;
        let result = if let Some(original) = original {
            let left = original.fragment(l.contour, l.fragment).ok_or_else(invalid)?;
            let right = original.fragment(r.contour, r.fragment).ok_or_else(invalid)?;
            qualified_fragment_pair_intersection(left, right, workspace, slot, pair_capacity, cancel)?
        } else {
            fragment_pair_intersection(left, right, workspace, slot, pair_capacity, cancel)?
        };
        let FragmentIntersectionStorage::Points(result) = result.into_storage() else {
            return Err(invalid());
        };
        let (first_point, second_point) = match result.points {
            CandidateKind::Empty => (None, None),
            CandidateKind::One(point) => (Some(point), None),
            CandidateKind::Two(first, second) => (Some(first), Some(second)),
        };
        for point in [first_point, second_point].into_iter().flatten() {
            points[point_count] = EventPointSlot::constructed(point);
            cuts[cut_count] = new_cut(l.carrier, point_count);
            cuts[cut_count + 1] = new_cut(r.carrier, point_count);
            point_count += 1;
            cut_count += 2;
        }
    }
    Ok((point_count, cut_count))
}

fn new_cut(carrier: usize, point: usize) -> EventCutSlot {
    EventCutSlot {
        carrier,
        point,
        ..EventCutSlot::default()
    }
}

pub(super) fn validate_connections(
    sources: &mut [EventSource],
    points: &[EventPointSlot<'_, '_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for (index, source) in sources.iter_mut().enumerate() {
        observe(cancel)?;
        source.endpoints = [points[2 * index].node, points[2 * index + 1].node];
        if source
            .next
            .is_some_and(|next| source.endpoints[1] != points[2 * next].node)
        {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
    }
    Ok(())
}
