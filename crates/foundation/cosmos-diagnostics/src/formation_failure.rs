/// 共享固定记录机制的有限失败分类。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormationFailure {
    RequiredCapacity,
    ArithmeticCapacity,
    StorageInvariant,
}
