//! 22新父与15必需来源的唯一const合成；P15为唯一运行期报价父。
mod frames;
mod support;
mod query;
mod gate;
pub(super) use query::creation_control_cost;

pub(super) const CREATION_STATIC_SUPPORTED: () =
    gate::require_creation_static_support(query::creation_preentry_control_cost());
const _: () = CREATION_STATIC_SUPPORTED;
