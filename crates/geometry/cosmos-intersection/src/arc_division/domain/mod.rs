//! 由实际圆弧比例推导精确候选坐标覆盖。

mod axis_series;
mod circle_pairs;
mod conjugate_quartic;
mod cover;
#[cfg(test)]
mod cover_tests;
mod decide;
mod orbit;
#[cfg(test)]
mod pair_tests;
mod plan;
mod rational_turn;
mod result;
mod root_order;
mod source_product;
mod trial;

pub use cover::{derive_arc_axis_cover, verify_arc_axis_cover};
pub use decide::decide_arc_ratio_domain;
pub use plan::{
    ArcDomainLayout, ArcDomainPlan, ArcDomainWorkspace, arc_domain_layout,
    arc_domain_layout_for_source, arc_domain_probe_words,
};
pub use result::ArcRatioDomain;
pub use source_product::arc_axis_coefficient_count;
