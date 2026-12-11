use cosmos_region_boundary::inset::Coordinate;

#[derive(Clone, Copy, Debug)]
pub(super) enum Value {
    Quotient(i64, i128, u64),
    Sum(Coordinate),
}
