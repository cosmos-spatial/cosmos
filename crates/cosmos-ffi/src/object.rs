use crate::{
    allocations::{Range, RANGES, range_size},
    parts::Parts,
    status::{HANDLE, INTERNAL, LIMIT, RANGE, Result, kernel},
};
use cosmos_api::{
    AlgebraicDistanceGeometry, AlgebraicNearestPoints, AlgebraicRegion, ContactCurves, DistanceGeometry,
    ErosionCurves, ErosionPoints, GridExport, GridGeometry, IsolatedPoints, Point, PointSet, Region,
    WireIsolatedPoints, WireSet, LineProjection, RegionMeasure, WireLength, bridge,
    AlgebraicClosedSegment, AlgebraicPoint, DiskContacts, NearestPoints, OffsetNearestPoints, RegionParts,
    RegionLocationReport, RoundBoundaryReport, WireVisitReport,
    MixedRegionChainTrace, RegionCoverageTrace, RoundBooleanTrace, RoundIntersectionTrace, RoundSegmentClearances, RoundUnionTrace, Triangulation, WireNetwork,
};
use std::mem::size_of;

pub(crate) enum Object {
    Region(Region),
    AlgebraicRegion(AlgebraicRegion),
    Wire(WireSet),
    Point(Point),
    PointSet(PointSet),
    Distance(AlgebraicNearestPoints),
    OffsetDistance(OffsetNearestPoints),
    OrdinaryDistance(NearestPoints),
    Grid(GridExport),
    Parts(Parts),
    ContactCurves(ContactCurves),
    IsolatedPoints(IsolatedPoints),
    WireIsolatedPoints(WireIsolatedPoints),
    ErosionCurves(ErosionCurves),
    ErosionPoints(ErosionPoints),
    Nearest(bridge::IndexedPointRegionDistances),
    Projection(LineProjection),
    AlgebraicProjection(cosmos_api::AlgebraicProjection),
    Scene(cosmos_api::SceneReport),
    RegionMeasure(RegionMeasure),
    WireLength(WireLength),
    Network(WireNetwork),
    RegionParts(RegionParts),
    DiskContacts(DiskContacts),
    RoundClearances(RoundSegmentClearances),
    RoundTrace(RoundUnionTrace),
    RoundBooleanTrace(RoundBooleanTrace),
    MixedChainTrace(MixedRegionChainTrace),
    CoverageTrace(RegionCoverageTrace),
    Locations(RegionLocationReport),
    RoundBoundary(RoundBoundaryReport),
    WireVisits(WireVisitReport),
    RoundIntersectionTrace(RoundIntersectionTrace),
    Mesh(Triangulation),
    AlgebraicPoint(AlgebraicPoint),
    AlgebraicSegment(AlgebraicClosedSegment),
}

#[derive(Default)]
pub(crate) struct Storage {
    pub(crate) ranges: [Range; RANGES],
    pub(crate) exclusive: u64,
}

impl Object {
    /// 只读借用已发布的二维材料。分项、追溯报告必须先移交区域。
    pub(crate) fn region_ref(&self) -> Result<cosmos_api::RegionRef<'_>> {
        match self {
            Self::Region(value) => Ok(value.into()),
            Self::AlgebraicRegion(value) => Ok(value.into()),
            _ => Err(HANDLE),
        }
    }

    pub(crate) fn grid_source(&self) -> Result<GridGeometry<'_>> {
        Ok(match self {
            Self::Region(value) => GridGeometry::Region(value),
            Self::AlgebraicRegion(value) => GridGeometry::AlgebraicRegion(value),
            Self::Wire(value) => GridGeometry::WireSet(value),
            Self::Point(value) => GridGeometry::Point(*value),
            Self::PointSet(value) => GridGeometry::PointSet(value),
            Self::ContactCurves(value) => GridGeometry::ContactCurves(value),
            Self::IsolatedPoints(value) => GridGeometry::IsolatedPoints(value),
            Self::WireIsolatedPoints(value) => GridGeometry::WireIsolatedPoints(value),
            Self::ErosionCurves(value) => GridGeometry::ErosionCurves(value),
            Self::ErosionPoints(value) => GridGeometry::ErosionPoints(value),
            Self::AlgebraicPoint(value) => GridGeometry::AlgebraicPoint(*value),
            Self::AlgebraicSegment(value) => GridGeometry::AlgebraicSegment(*value),
            _ => return Err(HANDLE),
        })
    }

    /// 槽本体由目录容量计费。单独列出可共享的独立申请与独占冻结载荷。
    pub(crate) fn storage(&self) -> Result<Storage> {
        match self {
            Self::Parts(value) => {
                let mut storage = Storage::default();
                for geometry in value.sources().into_iter().flatten() {
                    for range in geometry_storage(geometry)?.ranges {
                        if range[0] != range[1] && !storage.ranges.contains(&range) {
                            *storage.ranges.iter_mut().find(|entry| entry[0] == entry[1])
                                .ok_or(INTERNAL)? = range;
                        }
                    }
                }
                Ok(storage)
            }
            Self::Distance(value) => Ok(Storage {
                exclusive: bridge::distance_allocation_bytes(value), ..Storage::default()
            }),
            Self::OffsetDistance(value) => Ok(exclusive(value.allocation_bytes())),
            Self::OrdinaryDistance(value) => Ok(exclusive(value.allocation_bytes())),
            Self::Grid(value) => Ok(Storage {
                exclusive: bridge::grid_allocation_bytes(value), ..Storage::default()
            }),
            Self::Nearest(value) => Ok(Storage {
                exclusive: value.allocation_bytes(), ..Storage::default()
            }),
            Self::AlgebraicProjection(value) => Ok(exclusive(value.allocation_bytes())),
            Self::Scene(value) => Ok(exclusive(value.allocation_bytes())),
            Self::Projection(value) => Ok(Storage {
                exclusive: value.allocation_bytes(), ..Storage::default()
            }),
            Self::RegionMeasure(value) => Ok(Storage {
                exclusive: value.allocation_bytes(), ..Storage::default()
            }),
            Self::WireLength(value) => Ok(Storage {
                exclusive: value.allocation_bytes(), ..Storage::default()
            }),
            Self::Network(value) => shared(bridge::network_ranges(value)),
            Self::RegionParts(value) => Ok(exclusive(bridge::parts_allocation_bytes(value))),
            Self::DiskContacts(value) => Ok(exclusive(value.cost().result_allocation_bytes)),
            Self::RoundClearances(value) => Ok(exclusive(value.cost().result_allocation_bytes)),
            Self::RoundTrace(value) => shared(bridge::round_trace_ranges(value)),
            Self::RoundBooleanTrace(value) => shared(bridge::round_boolean_trace_ranges(value)),
            Self::Locations(value) => shared(bridge::location_report_ranges(value)),
            Self::RoundBoundary(value) => shared(bridge::round_boundary_ranges(value)),
            Self::WireVisits(value) => Ok(exclusive(bridge::wire_visit_allocation_bytes(value).map_err(kernel)?)),
            Self::CoverageTrace(value) => shared(bridge::coverage_trace_ranges(value)),
            Self::MixedChainTrace(value) => shared(bridge::mixed_chain_trace_ranges(value)),
            Self::RoundIntersectionTrace(value) => {
                let (ranges, exclusive) = bridge::round_contact_storage(value).map_err(kernel)?;
                Ok(Storage { ranges, exclusive })
            }
            Self::Mesh(value) => Ok(exclusive(value.allocation_bytes())),
            _ => geometry_storage(self.grid_source()?),
        }
    }

    /// 只有按引用重计的内联对象可从驻留账中扣除。单点由内核按值接受。
    pub(crate) fn borrowed_inline(&self) -> u64 {
        (match self {
            Self::Region(_) => size_of::<Region>(),
            Self::AlgebraicRegion(_) => size_of::<AlgebraicRegion>(),
            Self::Wire(_) => size_of::<WireSet>(),
            Self::PointSet(_) => size_of::<PointSet>(),
            Self::Distance(_) => size_of::<AlgebraicNearestPoints>(),
            Self::OffsetDistance(_) => size_of::<OffsetNearestPoints>(),
            Self::OrdinaryDistance(_) => size_of::<NearestPoints>(),
            Self::Grid(_) => size_of::<GridExport>(),
            Self::Point(_) | Self::AlgebraicPoint(_) | Self::AlgebraicSegment(_) => 0,
            Self::Network(_) => size_of::<WireNetwork>(),
            Self::RegionParts(_) => size_of::<RegionParts>(),
            Self::DiskContacts(_) => size_of::<DiskContacts>(),
            Self::RoundClearances(_) => size_of::<RoundSegmentClearances>(),
            Self::RoundTrace(_) => size_of::<RoundUnionTrace>(),
            Self::RoundBooleanTrace(_) => size_of::<RoundBooleanTrace>(),
            Self::Locations(_) => size_of::<RegionLocationReport>(),
            Self::RoundBoundary(_) => size_of::<RoundBoundaryReport>(),
            Self::WireVisits(_) => size_of::<WireVisitReport>(),
            Self::CoverageTrace(_) => size_of::<RegionCoverageTrace>(),
            Self::MixedChainTrace(_) => size_of::<MixedRegionChainTrace>(),
            Self::RoundIntersectionTrace(_) => size_of::<RoundIntersectionTrace>(),
            Self::Mesh(_) => size_of::<Triangulation>(),
            Self::Parts(_) => size_of::<Parts>(),
            Self::ContactCurves(_) => size_of::<ContactCurves>(),
            Self::IsolatedPoints(_) => size_of::<IsolatedPoints>(),
            Self::WireIsolatedPoints(_) => size_of::<WireIsolatedPoints>(),
            Self::ErosionCurves(_) => size_of::<ErosionCurves>(),
            Self::ErosionPoints(_) => size_of::<ErosionPoints>(),
            Self::Nearest(_) => size_of::<bridge::IndexedPointRegionDistances>(),
            Self::Projection(_) => size_of::<LineProjection>(),
            Self::AlgebraicProjection(_) => size_of::<cosmos_api::AlgebraicProjection>(),
            Self::Scene(_) => size_of::<cosmos_api::SceneReport>(),
            Self::RegionMeasure(_) => size_of::<RegionMeasure>(),
            Self::WireLength(_) => size_of::<WireLength>(),
        }) as u64
    }

    /// 与下游共同借用的两对象按内联身份和真实物理申请去重。
    /// 两对象各至多八个可共享区间。独立完整分配互斥，别名区间完全相同。
    pub(crate) fn borrowed(&self, second: Option<&Self>) -> Result<u64> {
        let left = self.storage()?;
        let bytes = self.borrowed_inline().checked_add(left.exclusive).ok_or(LIMIT)?;
        let first = sum_ranges(&left.ranges, &[], bytes)?;
        let Some(second) = second.filter(|value| !std::ptr::eq(self, *value)) else {
            return Ok(first);
        };
        let right = second.storage()?;
        let bytes = first.checked_add(second.borrowed_inline())
            .and_then(|size| size.checked_add(right.exclusive)).ok_or(LIMIT)?;
        sum_ranges(&right.ranges, &left.ranges, bytes)
    }

    pub(crate) fn distance_operand(&self) -> Result<(AlgebraicDistanceGeometry<'_>, bool)> {
        match self {
            Self::Region(region) => Ok((
                DistanceGeometry::Region(region).into(),
                region.is_empty(),
            )),
            Self::AlgebraicRegion(region) => Ok((
                AlgebraicDistanceGeometry::Region(region),
                region.is_empty(),
            )),
            Self::Wire(wire) => Ok((
                DistanceGeometry::Wire(wire).into(),
                wire.is_empty(),
            )),
            Self::Point(point) => Ok((DistanceGeometry::Point(*point).into(), false)),
            Self::AlgebraicPoint(value) => Ok((AlgebraicDistanceGeometry::Point(*value), false)),
            Self::AlgebraicSegment(value) => Ok((AlgebraicDistanceGeometry::Segment(*value), false)),
            Self::Parts(Parts::Inset(inset)) => Ok((
                AlgebraicDistanceGeometry::Inset(inset),
                inset.area.is_empty() && inset.curves.is_empty() && inset.points.is_empty(),
            )),
            _ => Err(HANDLE),
        }
    }

    /// 借出已发布对象中指定的一个真实点，保留原载荷的幅值地址。
    pub(crate) fn distance_at(&self, index: u64) -> Result<(AlgebraicDistanceGeometry<'_>, bool)> {
        if index == u64::MAX { return self.distance_operand(); }
        let value = match self {
            Self::Point(v) if index == 0 => DistanceGeometry::Point(*v).into(),
            Self::Point(_) => return Err(RANGE),
            Self::AlgebraicPoint(v) if index == 0 => AlgebraicDistanceGeometry::Point(*v),
            Self::AlgebraicPoint(_) => return Err(RANGE),
            Self::OrdinaryDistance(v) => AlgebraicDistanceGeometry::PointView(match index {
                0 => v.left(),
                1 => v.right(),
                _ => return Err(RANGE),
            }),
            Self::AlgebraicSegment(v) => AlgebraicDistanceGeometry::Point(
                *v.endpoints().get(index as usize).ok_or(RANGE)?,
            ),
            Self::Network(v) => DistanceGeometry::WirePoint(v.point(index as usize).ok_or(RANGE)?).into(),
            Self::PointSet(v) => DistanceGeometry::Point(v.get(index).map_err(kernel)?).into(),
            Self::Region(v) => DistanceGeometry::RegionPoint(v.point(index as usize).ok_or(RANGE)?).into(),
            Self::Wire(v) => DistanceGeometry::WirePoint(v.point(index as usize).ok_or(RANGE)?).into(),
            Self::IsolatedPoints(v) => DistanceGeometry::RegionPoint(v.point(index as usize).ok_or(RANGE)?).into(),
            Self::WireIsolatedPoints(v) => DistanceGeometry::WirePoint(v.point(index as usize).ok_or(RANGE)?).into(),
            Self::ErosionPoints(v) => AlgebraicDistanceGeometry::PointView(v.point(index as usize).ok_or(RANGE)?),
            _ => return Err(HANDLE),
        };
        Ok((value, false))
    }
}

fn shared<const N: usize>(value: cosmos_api::Result<[Range; N]>) -> Result<Storage> {
    let mut storage = Storage::default();
    storage.ranges[..N].copy_from_slice(&value.map_err(kernel)?);
    Ok(storage)
}

fn exclusive(bytes: u64) -> Storage { Storage { exclusive: bytes, ..Storage::default() } }

pub(crate) fn geometry_storage(value: GridGeometry<'_>) -> Result<Storage> {
    match value {
        GridGeometry::Region(v) => shared(bridge::region_ranges(v)),
        GridGeometry::AlgebraicRegion(v) => shared(bridge::algebraic_region_ranges(v)),
        GridGeometry::WireSet(v) => shared(bridge::wire_ranges(v)),
        GridGeometry::PointSet(v) => shared(v.borrowed_allocation_ranges()),
        GridGeometry::Point(_) | GridGeometry::AlgebraicPoint(_) | GridGeometry::AlgebraicSegment(_) => {
            Ok(Storage::default())
        }
        GridGeometry::ContactCurves(v) => shared(v.borrowed_allocation_ranges()),
        GridGeometry::IsolatedPoints(v) => shared(v.borrowed_allocation_ranges()),
        GridGeometry::WireIsolatedPoints(v) => shared(v.borrowed_allocation_ranges()),
        GridGeometry::ErosionCurves(v) => shared(bridge::erosion_curve_ranges(v)),
        GridGeometry::ErosionPoints(v) => shared(bridge::erosion_point_ranges(v)),
        _ => Err(HANDLE),
    }
}

fn sum_ranges(ranges: &[Range], seen: &[Range], mut bytes: u64) -> Result<u64> {
    for (index, &range) in ranges.iter().enumerate() {
        if !seen.contains(&range) && !ranges[..index].contains(&range) {
            bytes = bytes.checked_add(range_size(range)?).ok_or(LIMIT)?;
        }
    }
    Ok(bytes)
}
