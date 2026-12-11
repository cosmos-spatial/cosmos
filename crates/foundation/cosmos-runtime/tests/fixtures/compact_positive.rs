use cosmos_foundation::CancellationToken;
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,compact_control_cost};
fn main() {
    let e = compact_control_cost::<u32>().unwrap();
    let layout = BufferLayout::<u32>::for_capacity(4).unwrap();
    let ledger = ResourceLedger::new(0,e,e+24,e+24).unwrap();
    let mut owner = BudgetedBuffer::try_allocate(&ledger,layout).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    let owner = owner.try_compact(CancellationToken::empty()).ok().unwrap();
    assert_eq!(owner.capacity(),2); assert_eq!(owner.as_slice(),&[11,22]);
    let owner = owner.freeze(2).ok().unwrap();
    assert_eq!(owner.read(1).unwrap(),22); drop(owner);
    assert_eq!(ledger.snapshot().used,e); ledger.seal().unwrap();
}
