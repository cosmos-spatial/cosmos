/// 三种线面请求共享原子排列。只有普通交签发独立点表。
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Mode {
    Intersection,
    Difference,
    Ordinary,
}
