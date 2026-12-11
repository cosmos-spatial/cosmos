//! 单一有向圆弧的精确中点与指定比例候选核验。

mod complex_table;
mod domain;
mod midpoint;
mod midpoint_check;
mod midpoint_coordinates;
mod midpoint_field;
mod midpoint_relative;
mod midpoint_result;
mod phase_order;
mod ratio;
mod winding;

pub use midpoint::arc_midpoint;
pub use domain::{ArcDomainLayout, ArcDomainPlan, ArcDomainWorkspace, ArcRatioDomain, arc_axis_coefficient_count,
    arc_domain_layout, arc_domain_layout_for_source, arc_domain_probe_words, decide_arc_ratio_domain,
    derive_arc_axis_cover, verify_arc_axis_cover};
pub use midpoint_check::verify_arc_midpoint;
pub use midpoint_result::ArcMidpoint;
pub use ratio::verify_arc_ratio_point;

use crate::{
    ArcDirection, FragmentPointLocation, PointInput, PrimitiveFragment, QualifiedFragment,
    RationalCircleInput,
    overlap_preflight::{bits, endpoint_fits, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::QuadraticComparisonCapacity;

struct ArcInput<'a, 'n, 'd> {
    endpoints: [PointInput<'a, 'n, 'd>; 2],
    circle: RationalCircleInput<'a, 'n, 'd>,
    direction: ArcDirection,
}

fn arc<'a, 'n, 'd>(source: QualifiedFragment<'a, 'n, 'd>) -> Result<ArcInput<'a, 'n, 'd>> {
    match source.fragment() {
        PrimitiveFragment::Arc {
            circle,
            endpoints,
            direction,
        } => Ok(ArcInput {
            endpoints,
            circle,
            direction,
        }),
        PrimitiveFragment::Segment { .. } => Err(Error::new(ErrorCode::ContractMismatch)),
    }
}

fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}

fn short() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

fn location(
    source: QualifiedFragment<'_, '_, '_>,
    input: &ArcInput<'_, '_, '_>,
    candidate: PointInput<'_, '_, '_>,
    (buffer, capacity): (&mut [u32], &QuadraticComparisonCapacity),
    cancel: CancellationToken<'_>,
) -> Result<FragmentPointLocation> {
    observe(cancel)?;
    let limit = capacity.input_max_bits();
    let circle = input.circle;
    if buffer.len() < capacity.amplitude_layout().capacity()
        || [circle.h, circle.k, circle.radius_squared]
            .into_iter()
            .any(|r| bits(r) > limit)
        || [input.endpoints[0], input.endpoints[1], candidate]
            .into_iter()
            .any(|p| !endpoint_fits(p, limit))
    {
        return Err(short());
    }
    source.locate_point(candidate, buffer, capacity, cancel)
}
