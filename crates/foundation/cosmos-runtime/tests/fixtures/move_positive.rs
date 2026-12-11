use cosmos_runtime::ResourceLedger;

fn main() {
    let ledger = ResourceLedger::new(1, 2, 10, 10).unwrap();
    let moved_ledger = ledger;
    let pending = moved_ledger.lock(3).unwrap();
    let moved_pending = pending;
    let live = moved_pending.complete();
    let moved_live = live;
    assert_eq!(moved_live.bytes(), 3);
    moved_live.release();
    let pending = moved_ledger.lock(2).unwrap();
    let moved_pending = pending;
    moved_pending.cancel();
    moved_ledger.seal().unwrap();
}
