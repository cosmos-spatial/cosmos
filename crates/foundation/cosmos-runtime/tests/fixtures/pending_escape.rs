use cosmos_runtime::ResourceLedger;

fn main() {
    let pending;
    {
        let ledger = ResourceLedger::new(0, 0, 1, 1).unwrap();
        pending = ledger.lock(1).unwrap();
    }
    pending.cancel();
}
