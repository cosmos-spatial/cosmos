use super::{frames as f, owner_frames as o, arithmetic::sum};

/// 24 个源码父帧的完整受检和；只在 const 内消费，不建立运行期项表。
pub(super) const fn terms<K>() -> [(u64,Option<u64>);24] {
    let drops = o::drops::<K>();
    [(1,f::check::<K>()),(1,f::finish::<K>()),(1,f::handoff::<K>()),(1,f::verify::<K>()),(1,f::verify_view::<K>()),
     (1,f::prepare()),(1,f::scan_loop::<K>()),(1,f::step::<K>()),(1,f::branch()),
     (1,f::leaf()),(1,f::mark()),(1,f::packed::<K>()),(1,f::to_u64()),(1,f::add64()),
     (1,f::observe()),(1,o::slice()),(1,drops[0]),(1,drops[1]),(1,drops[2]),
     (1,drops[3]),(1,drops[4]),(1,drops[5]),(1,o::query()),(1,o::combine())]
}
pub(super) const fn compute<K>() -> Option<u64> { sum(&terms::<K>()) }
