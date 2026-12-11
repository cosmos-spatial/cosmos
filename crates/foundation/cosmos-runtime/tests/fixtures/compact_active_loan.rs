use cosmos_foundation::CancellationToken;
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,compact_control_cost};
fn main() {
    let e = compact_control_cost::<u32>().unwrap();
    let layout = BufferLayout::<u32>::for_capacity(2).unwrap();
    let ledger = ResourceLedger::new(0,e,e+16,e+16).unwrap();
    let mut owner = BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout).unwrap();
    let mut loan = owner.loan();
    let _ = owner.try_compact(CancellationToken::empty());
    loan.append(1).unwrap();
}
