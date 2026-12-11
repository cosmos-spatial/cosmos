#![forbid(unsafe_code)]

use core::mem::{MaybeUninit, forget};

/// 隔离错误 owner：仅用栈存储重现长度事实丢失，不申请真实堆块。
struct WrongOwner {
    storage: [MaybeUninit<u32>; 1],
    initialized: usize,
}

impl WrongOwner {
    fn new() -> Self {
        Self { storage: [MaybeUninit::uninit(); 1], initialized: 0 }
    }

    fn len(&self) -> usize {
        self.initialized
    }

    /// 故意复制长度：loan 写入后，owner 必须等待析构回写才能看到新前缀。
    fn loan(&mut self) -> WrongLoan<'_> {
        WrongLoan {
            storage: &mut self.storage,
            initialized: self.initialized,
            owner_initialized: &mut self.initialized,
        }
    }
}

/// 故意保留两份长度事实；forget 会绕过本类型的唯一回写入口。
struct WrongLoan<'a> {
    storage: &'a mut [MaybeUninit<u32>],
    initialized: usize,
    owner_initialized: &'a mut usize,
}

impl WrongLoan<'_> {
    /// 先写合法标量再增长 loan 自己的长度；容量不足时保持原状。
    /// 时间及额外空间 O(1)，不会读取未初始化槽或取得存储所有权。
    fn append(&mut self, value: u32) -> Result<(), ()> {
        if self.initialized == self.storage.len() {
            return Err(());
        }
        self.storage[self.initialized].write(value);
        self.initialized += 1;
        Ok(())
    }

    fn len(&self) -> usize {
        self.initialized
    }
}

impl Drop for WrongLoan<'_> {
    fn drop(&mut self) {
        *self.owner_initialized = self.initialized;
    }
}

#[test]
fn forgotten_loan_preserves_owner_initialized_prefix() {
    let mut owner = WrongOwner::new();
    assert_eq!(owner.len(), 0);
    let mut loan = owner.loan();
    assert_eq!(loan.append(37), Ok(()));
    assert_eq!(loan.len(), 1);
    forget(loan);

    // 只查询长度，不把错误事实用于形成切片或读取未初始化字节。
    assert_eq!(owner.len(), 1, "遗忘 loan 后 owner 必须保留已写初始化前缀");
}
