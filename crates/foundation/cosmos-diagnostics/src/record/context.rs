//! 输入与资源形成组共用的具名传值叶。

use crate::facts::NumberFact;

/// 精确复制一个整数事实；Known绑定引用后复制u64，其余直接重建成员。
/// 不要求公开Copy/Clone，不分配或保存借用；时间及额外空间O(1)。
pub(crate) fn copy_number_fact(value: &NumberFact) -> NumberFact {
    match value {
        NumberFact::Known(value) => {
            let number = *value;
            NumberFact::Known(number)
        }
        NumberFact::Unavailable => NumberFact::Unavailable,
        NumberFact::NotApplicable => NumberFact::NotApplicable,
    }
}
