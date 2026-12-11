use core::cell::Cell;

/// 隔离 RED 的完整数值快照；`open` 只表示本反例所需的初始状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot {
    open: bool,
    borrowed: u64,
    exit: u64,
    used: u64,
    pending: u64,
    reserved: u64,
    high_water: u64,
    limit: u64,
}

/// 仅供隔离反例的错误替身，不是 Runtime 的生产实现。
struct WrongLedger {
    book: Cell<Snapshot>,
}

impl WrongLedger {
    /// 固定 B=1、E=U=2、P=0、H=3、R=7、L=10，余量为 4。
    fn new_fixture() -> Self {
        Self {
            book: Cell::new(Snapshot {
                open: true,
                borrowed: 1,
                exit: 2,
                used: 2,
                pending: 0,
                reserved: 7,
                high_water: 3,
                limit: 10,
            }),
        }
    }

    fn snapshot(&self) -> Snapshot {
        self.book.get()
    }

    /// 故意在预算判断前写入 P，破坏拒绝时保持完整快照的合同。
    ///
    /// 本反例仅传入 5，所有算术可表示；时间与额外空间均为 O(1)。
    /// 不取得存储、不签发费用责任、不调用外部代码，Cell 状态不跨线程。
    fn lock(&self, bytes: u64) -> Result<(), &'static str> {
        let mut book = self.snapshot();
        let available = book.reserved - (book.borrowed + book.used + book.pending);
        book.pending += bytes;
        self.book.set(book);
        if bytes > available {
            return Err("BudgetExceeded");
        }
        book.high_water = book.high_water.max(book.borrowed + book.used + book.pending);
        self.book.set(book);
        Ok(())
    }
}

#[test]
fn lock_budget_rejection_preserves_snapshot() {
    let ledger = WrongLedger::new_fixture();
    let before = ledger.snapshot();
    assert_eq!(ledger.lock(5), Err("BudgetExceeded"));
    assert_eq!(ledger.snapshot(), before, "预算拒绝必须保持完整账目快照");
}
