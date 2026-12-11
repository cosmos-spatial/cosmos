/// 同批两份材料的正则化布尔操作。差集按调用顺序从 A 中减去 B。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MaterialBooleanOperation {
    Intersection,
    Union,
    Difference,
    /// 仅一份输入包含的开面，取其并的闭包。
    SymmetricDifference,
}
