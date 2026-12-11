use cosmos_runtime::ResourceLedger;

fn main() {
    let ledger = ResourceLedger::new(0, 0, 1, 1).unwrap();
    let live = ledger.lock(1).unwrap().complete();
    live.release();
    live.release();
}
