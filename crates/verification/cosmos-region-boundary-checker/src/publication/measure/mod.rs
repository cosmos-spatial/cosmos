//! 从权威冻结边直接构造有证度量并签发实际封存界。

mod algebraic;
mod algebraic_projection;
mod angle;
mod entry;
mod evaluate;
mod geometry;
mod projection;
#[cfg(test)]
mod projection_tests;
mod result;
mod source;
mod unit;
mod wire_scope;
mod visits;
mod run_length;
#[cfg(test)]
mod run_length_tests;
#[cfg(test)]
mod visits_tests;
pub use wire_scope::WireLengthScope;

#[cfg(test)]
mod tests;

pub use entry::{measure_algebraic_curves, measure_algebraic_region, measure_published_contacts, measure_published_region, measure_published_wire};
pub use algebraic_projection::measure_algebraic_projection;
pub use projection::measure_projection;
pub use result::{MeasureCost, MeasureInterval, PublishedRegionMeasure, PublishedWireLength};
pub use unit::MeasureUnit;
