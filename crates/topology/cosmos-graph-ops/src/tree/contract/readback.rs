use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::{Position,U64KeySource};

/// 每叶先经真实来源读取，再受检核同一原始输入；O(1)，无申请或共享写。
/// Source/输入保活，位置必须来自同一来源；错源保持ContractMismatch，
/// 内部越界/不同键为IIV。原值u64完全精确，不构造几何或替代Checker。
pub(super) fn leaf_readback<K>(source: &U64KeySource<'_,K>, keys: &[u64],
    position: Position<'_,K>) -> Result<()> {
    let mut numeric = source.read(position);
    let actual = numeric?;
    let number = position.index();
    let converted = reference_index(number);
    let index = converted?;
    numeric = reference_read(keys,index);
    let expected = numeric?;
    let invalid = actual != expected;
    if invalid { Err(Error::new(ErrorCode::InternalInvariantViolation)) } else { Ok(()) }
}

/// 真实受检转换，无截断；不能表示意味着内部不变量失效，O(1)、无申请。
fn reference_index(number: u64) -> Result<usize> {
    let checked = cosmos_foundation::checked::checked_u64_to_usize(number);
    match checked {
        Some(index) => Ok(index),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 真实slice.get叶读取；越界IIV，不以索引panic代替错误，O(1)、无申请。
fn reference_read(keys: &[u64], index: usize) -> Result<u64> {
    let found = keys.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
