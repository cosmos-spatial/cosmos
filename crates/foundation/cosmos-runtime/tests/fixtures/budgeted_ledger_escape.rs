use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

fn main() {
    let owner;
    {
        let ledger = ResourceLedger::new(0, 0, 4, 4).unwrap();
        owner = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
    }
    std::hint::black_box(owner.len());
}
