//! 数学整数的三个互斥符号分类，不以枚举声明顺序定义数值排序。

/// 精确整数符号；Zero 当且仅当受控整数的规范幅值为空。
/// 复制只复制分类，无默认值、隐式比较或独立构造整数的权限。
#[derive(Copy, Clone)]
pub enum IntegerSign {
    Negative,
    Zero,
    Positive,
}
