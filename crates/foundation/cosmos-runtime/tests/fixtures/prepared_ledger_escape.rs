use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};

fn main() {
    let ledger = ResourceLedger::new(0,4096,8192,8192).unwrap();
    let owner = BudgetedBuffer::try_allocate(&ledger,BufferLayout::<u32>::for_capacity(0).unwrap()).unwrap();
    let frozen = match owner.freeze(0) { Ok(owner)=>owner,Err(_)=>panic!("应封存") };
    let prepared: PreparedResult<'static,u32> = match frozen.try_prepare_shared() {
        Ok(prepared)=>prepared, Err(_)=>panic!("应准备"),
    };
    drop(prepared);
}
