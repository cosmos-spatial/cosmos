use core::sync::atomic::{AtomicUsize, Ordering};
use cosmos_foundation::{Error, ErrorCode, Result};

pub(super) const MAX_SHARED: usize = isize::MAX as usize;

/// 活跃持有前件下的共用CAS单步；先检查上限，超限绝不改计数。
/// 成功增持返回true；竞争失败写回观察值并返回false供外层重试。
/// maximum仅私有测试采用小值，生产固定MAX_SHARED；current<maximum
/// 证明current+1不溢出。无申请/释放，单步O(1)，不承诺循环wait-free。
pub(super) fn increment_step(strong: &AtomicUsize, current: &mut usize, maximum: usize) -> Result<bool> {
    if *current >= maximum {
        return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    }
    match strong.compare_exchange_weak(*current, *current + 1, Ordering::Relaxed, Ordering::Relaxed) {
        Ok(_) => Ok(true),
        Err(observed) => { *current = observed; Ok(false) }
    }
}
