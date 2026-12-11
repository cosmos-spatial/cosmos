//! 测试专用逐笔数学模型：只保存责任分类，以 u128 重新求和，不维护生产增减缓存。

use cosmos_foundation::ErrorCode;
use cosmos_runtime::{LedgerSnapshot, LedgerState, LiveCharge, PendingCharge, ResourceLedger};

use super::assert_failure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Pending,
    Live,
    Consumed,
}

struct Entry {
    bytes: u128,
    class: Class,
}

struct Model {
    borrowed: u128,
    exit: u128,
    reserved: u128,
    limit: u128,
    sealed: bool,
    entries: Vec<Entry>,
    observed_totals: Vec<u128>,
}

impl Model {
    fn new(borrowed: u64, exit: u64, reserved: u64, limit: u64) -> Self {
        Self {
            borrowed: u128::from(borrowed), exit: u128::from(exit),
            reserved: u128::from(reserved), limit: u128::from(limit), sealed: false,
            entries: Vec::new(), observed_totals: vec![u128::from(borrowed) + u128::from(exit)],
        }
    }

    fn sum(&self, class: Class) -> u128 {
        self.entries.iter().filter(|entry| entry.class == class).map(|entry| entry.bytes).sum()
    }

    fn total(&self) -> u128 {
        self.borrowed + self.exit + self.sum(Class::Pending) + self.sum(Class::Live)
    }

    fn observe(&mut self) {
        self.observed_totals.push(self.total());
    }

    fn snapshot(&self) -> LedgerSnapshot {
        fn narrow(value: u128) -> u64 { u64::try_from(value).unwrap() }
        LedgerSnapshot {
            state: if self.sealed { LedgerState::Sealed } else { LedgerState::Open },
            borrowed: narrow(self.borrowed), exit: narrow(self.exit),
            used: narrow(self.exit + self.sum(Class::Live)), pending: narrow(self.sum(Class::Pending)),
            reserved: narrow(self.reserved),
            high_water: narrow(*self.observed_totals.iter().max().unwrap()), limit: narrow(self.limit),
        }
    }

    fn lock(&mut self, bytes: u64) -> Result<usize, ErrorCode> {
        if self.sealed || bytes == 0 { return Err(ErrorCode::InternalInvariantViolation); }
        if self.total() + u128::from(bytes) > self.reserved { return Err(ErrorCode::BudgetExceeded); }
        let id = self.entries.len();
        self.entries.push(Entry { bytes: u128::from(bytes), class: Class::Pending });
        self.observe();
        Ok(id)
    }

    fn reclassify(&mut self, id: usize, expected: Class, replacement: Class) {
        assert_eq!(self.entries[id].class, expected);
        self.entries[id].class = replacement;
        self.observe();
    }

    fn seal(&mut self) -> Result<(), ErrorCode> {
        if self.sealed || self.entries.iter().any(|entry| entry.class != Class::Consumed) {
            return Err(ErrorCode::InternalInvariantViolation);
        }
        self.sealed = true;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Step {
    Lock(usize, u64),
    Complete(usize),
    Cancel(usize),
    Release(usize),
    DropPending(usize),
    ForgetPending(usize),
    DropLive(usize),
    ForgetLive(usize),
    Seal,
}

/// 固定短序列只对数值责任操作，不取得或泄漏真实物理存储。
pub(super) fn run(borrowed: u64, exit: u64, reserved: u64, limit: u64, steps: &[Step]) {
    let ledger = ResourceLedger::new(borrowed, exit, reserved, limit).unwrap();
    let other = ResourceLedger::new(2, 1, 8, 9).unwrap();
    let other_pending = other.lock(2).unwrap();
    let other_before = other.snapshot();
    let mut model = Model::new(borrowed, exit, reserved, limit);
    let mut pending: [Option<PendingCharge<'_>>; 4] = core::array::from_fn(|_| None);
    let mut live: [Option<LiveCharge<'_>>; 4] = core::array::from_fn(|_| None);
    let mut ids = [None; 4];
    assert_eq!(ledger.snapshot(), model.snapshot());
    for &step in steps {
        match step {
            Step::Lock(slot, bytes) => {
                assert!(pending[slot].is_none() && live[slot].is_none());
                match model.lock(bytes) {
                    Ok(id) => {
                        let charge = ledger.lock(bytes).unwrap();
                        assert_eq!(charge.bytes(), bytes);
                        pending[slot] = Some(charge);
                        ids[slot] = Some(id);
                    }
                    Err(code) => assert_failure(ledger.lock(bytes), code),
                }
            }
            Step::Complete(slot) => {
                let id = ids[slot].unwrap();
                model.reclassify(id, Class::Pending, Class::Live);
                let charge = pending[slot].take().unwrap().complete();
                assert_eq!(u128::from(charge.bytes()), model.entries[id].bytes);
                assert!(live[slot].is_none());
                live[slot] = Some(charge);
            }
            Step::Cancel(slot) => {
                model.reclassify(ids[slot].take().unwrap(), Class::Pending, Class::Consumed);
                pending[slot].take().unwrap().cancel();
            }
            Step::Release(slot) => {
                model.reclassify(ids[slot].take().unwrap(), Class::Live, Class::Consumed);
                live[slot].take().unwrap().release();
            }
            Step::DropPending(slot) => {
                drop(pending[slot].take().unwrap());
                ids[slot] = None;
            }
            Step::ForgetPending(slot) => {
                core::mem::forget(pending[slot].take().unwrap());
                ids[slot] = None;
            }
            Step::DropLive(slot) => {
                drop(live[slot].take().unwrap());
                ids[slot] = None;
            }
            Step::ForgetLive(slot) => {
                core::mem::forget(live[slot].take().unwrap());
                ids[slot] = None;
            }
            Step::Seal => match model.seal() {
                Ok(()) => ledger.seal().unwrap(),
                Err(code) => assert_failure(ledger.seal(), code),
            },
        }
        // 票据丢弃/遗忘只移走 Rust 绑定；模型原始逐笔责任继续参与数学求和。
        assert_eq!(ledger.snapshot(), model.snapshot(), "step={step:?}");
        assert_eq!(other.snapshot(), other_before, "不同来源账目被影响：{step:?}");
    }
    assert!(pending.iter().all(Option::is_none));
    assert!(live.iter().all(Option::is_none));
    other_pending.cancel();
    other.seal().unwrap();
}
