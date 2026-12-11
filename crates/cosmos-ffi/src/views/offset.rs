use super::{OFFSET_METRIC, Scalar};
use crate::{abi::Handle, object::Object, status::{HANDLE, RANGE, Result}};
use cosmos_api::{OffsetNearestCoordinate, OffsetNearestPoints, OffsetSquaredDistance, bridge::GridScalar};

#[repr(C)]
struct Coordinate {
    origin: Scalar,
    toward: Scalar,
    radius_nm: u32,
    reserved: u32,
}

#[repr(C)]
pub(crate) struct OffsetPair {
    source_squared: Scalar,
    radius_sum_nm: u64,
    separated: u32,
    reserved: u32,
    coordinates: [Coordinate; 4],
}

pub(crate) fn offset_pair(owner: Handle, value: &OffsetNearestPoints) -> OffsetPair {
    let (separated, radius_sum_nm) = match value.squared_distance() {
        OffsetSquaredDistance::Zero => (0, 0),
        OffsetSquaredDistance::Offset { radius_nm, .. } => (1, radius_nm),
    };
    let field = |row, field| Scalar { owner, row, table: OFFSET_METRIC, field };
    let [x, y] = value.left();
    let [u, v] = value.right();
    let values = [x, y, u, v];
    let coordinates = std::array::from_fn(|row| {
        let origin = field(row as u64, 0);
        let (toward, radius_nm) = match values[row] {
            OffsetNearestCoordinate::Original(_) => (Scalar::default(), 0),
            OffsetNearestCoordinate::Shifted { radius_nm, .. } => (field(row as u64, 1), radius_nm),
        };
        Coordinate { origin, toward, radius_nm, reserved: 0 }
    });
    OffsetPair { source_squared: field(4, 0), radius_sum_nm, separated, reserved: 0, coordinates }
}

pub(super) fn scalar(object: &Object, row: usize, field: usize) -> Result<GridScalar<'_>> {
    let Object::OffsetDistance(value) = object else { return Err(HANDLE); };
    let value = match (row, field) {
        (4, 0) => value.source_squared_distance(),
        (0..=3, 0..=1) => {
            let points = if row < 2 { value.left() } else { value.right() };
            match (points[row % 2], field) {
                (OffsetNearestCoordinate::Original(origin), 0)
                | (OffsetNearestCoordinate::Shifted { origin, .. }, 0) => origin,
                (OffsetNearestCoordinate::Shifted { toward, .. }, 1) => toward,
                _ => return Err(RANGE),
            }
        }
        _ => return Err(RANGE),
    };
    Ok(GridScalar::General(value))
}
