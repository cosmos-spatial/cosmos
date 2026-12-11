//! 从已检规范游走及逐边归属派生分量键。

mod capacity;
mod group;
mod key;
mod result;
mod run;

pub use capacity::{
    RegionBoundaryComponentKeysCapacity, RegionBoundaryComponentKeysStorage,
    region_boundary_component_keys_capacity,
};
pub use key::RegionBoundaryComponentKey;
pub use result::RegionBoundaryComponentKeys;
pub use run::build_region_boundary_component_keys;

use crate::RegionBoundaryWalkStarts;

// 只读来源各层的借期均可缩短为本层对实际起点结果的借期。
type WalkStarts<'s> = RegionBoundaryWalkStarts<'s, 's, 's, 's, 's, 's, 's, 's, 's, 's, 's, 's, 's>;
