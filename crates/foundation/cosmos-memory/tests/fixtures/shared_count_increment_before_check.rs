#![forbid(unsafe_code)]

//! 隔离 RED：独立小计数替身，故意先加后检查，验证失败保持合同。

use cosmos_foundation::{Error, ErrorCode, Result};
use core::sync::atomic::{AtomicUsize, Ordering};

/// 故意错误的增持替身；输入是独立计数及小上限，不关联实际共享 owner。
///
/// 前件：本测试只以计数 2、上限 2 单线程调用，远离整数回绕边界。
/// 返回超限错误时应保持原计数；本错误实现先加 1，专门违反此后件。
/// 时间和额外空间为 O(1)，不取得真实块、创建句柄或访问裸地址。
/// 原子仅模拟计数更新；没有载荷寿命、最后释放或跨线程行为。
fn wrong_try_add_ref(strong: &AtomicUsize, maximum: usize) -> Result<()> {
    let previous = strong.fetch_add(1, Ordering::Relaxed);
    if previous >= maximum {
        return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    }
    Ok(())
}

#[test]
fn shared_count_capacity_failure_preserves_count() {
    const SMALL_MAXIMUM: usize = 2;
    let strong = AtomicUsize::new(SMALL_MAXIMUM);

    let error = wrong_try_add_ref(&strong, SMALL_MAXIMUM)
        .expect_err("到达小上限时必须拒绝增持");
    assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(
        strong.load(Ordering::Relaxed),
        SMALL_MAXIMUM,
        "增持超限失败必须保持原引用计数"
    );
}
