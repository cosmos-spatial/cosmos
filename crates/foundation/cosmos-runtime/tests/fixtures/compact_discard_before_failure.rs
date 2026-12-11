#![forbid(unsafe_code)]

//! 隔离RED：固定数组模拟拥有值，故意在替换取得成功前丢弃原数据。

use cosmos_foundation::{Error, ErrorCode, Result};

struct WrongOwner {
    values: [u64;4],
    len: usize,
    capacity: usize,
}

/// 只模拟失败分类，不取得真实块，无申请、泄漏或裸地址访问。
fn acquire_replacement() -> Result<[u64;4]> {
    Err(Error::new(ErrorCode::AllocationFailed))
}

impl WrongOwner {
    /// 故意错误：先抹掉原值和容量事实，随后才模拟新块取得失败。
    /// 固定数组始终初始化，时间和额外空间O(1)，不接触真实资源链。
    fn try_compact(mut self) -> core::result::Result<Self,(Error,Self)> {
        self.values = [0;4];
        self.len = 0;
        self.capacity = 0;
        match acquire_replacement() {
            Err(error) => Err((error,self)),
            Ok(values) => Ok(Self { values, len:2, capacity:2 }),
        }
    }
}

#[test]
fn compact_allocation_failure_preserves_original_values() {
    let original = WrongOwner { values:[11,22,0,0], len:2, capacity:4 };
    assert!(original.len < original.capacity);
    let (error,returned) = match original.try_compact() {
        Err(value) => value,
        Ok(_) => panic!("模拟取得必须失败"),
    };
    assert_eq!(error.code,ErrorCode::AllocationFailed);
    assert_eq!(
        &returned.values[..returned.len],
        &[11,22],
        "容量整理取得失败必须完整保留原值及顺序"
    );
}
