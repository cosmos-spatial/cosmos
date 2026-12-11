use super::{frames as h,arithmetic::{sum,maximum}};

#[derive(Clone, Copy)]
pub(super) struct Paths {
    pub copy: Option<u64>, pub prefix: Option<u64>, pub reverse: Option<u64>, pub restore: Option<u64>,
    pub write_header: Option<u64>, pub observe: Option<u64>, pub build: Option<u64>, pub query: Option<u64>,
}

/// 完整祖先和助手的实际串行父路径；所有新对象由各 H 保守计量。
pub(super) const fn compute() -> Paths {
    let copy = sum(&[(1,h::build()),(1,h::copy_loop()),(1,h::copy_step()),
        (1,maximum(&[h::observe(),h::read64(),h::to_u64(),h::to_usize(),h::add64(),h::slot()]))]);
    let prefix = sum(&[(1,h::build()),(1,h::prefix_loop()),(1,h::prefix_step()),
        (1,maximum(&[h::observe(),h::read64(),h::add64(),h::slot()]))]);
    let reverse = sum(&[(1,h::build()),(1,h::reverse_loop()),(1,h::reverse_step()),
        (1,maximum(&[h::observe(),h::read64(),h::to_usize(),h::to_u64(),h::slot()]))]);
    let restore = sum(&[(1,h::build()),(1,h::restore_loop()),(1,h::restore_step()),
        (1,maximum(&[h::observe(),h::read64(),h::slot()]))]);
    let write_header = sum(&[(1,h::build()),(1,h::write64()),(1,h::slot())]);
    let observe = sum(&[(1,h::build()),(1,h::observe())]);
    Paths { copy,prefix,reverse,restore,write_header,observe,build:h::build(),query:h::query() }
}

/// 非主导路径未知也返回 None；不是只择可报价的路径。
pub(super) const fn aggregate(paths: Paths) -> Option<u64> {
    maximum(&[paths.copy,paths.prefix,paths.reverse,paths.restore,paths.write_header,paths.observe,paths.build,paths.query])
}
