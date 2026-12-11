/// 点在有向非零闭片段上的精确位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FragmentPointLocation {
    Start,
    End,
    Interior,
    Outside,
}
