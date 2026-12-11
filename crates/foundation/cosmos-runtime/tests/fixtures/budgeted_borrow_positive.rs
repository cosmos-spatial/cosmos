use cosmos_memory::{BufferLayout, OwnedBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, two_buffer_control_cost};

fn main() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
    {
        let mut loan = owner.loan();
        loan.append(7).unwrap();
        let view = loan.as_slice();
        assert_eq!(view, &[7]);
    }
    let moved = owner;
    let frozen = moved.freeze(1).ok().unwrap();
    assert_eq!(frozen.as_slice(), &[7]);
    let e = two_buffer_control_cost::<u32>().unwrap();
    let ledger = ResourceLedger::new(0, e, e + 4, e + 4).unwrap();
    {
        let mut wrapper = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
        wrapper.loan().append(9).unwrap();
        let moved = wrapper;
        let frozen = moved.freeze(1).ok().unwrap();
        assert_eq!(frozen.as_slice(), &[9]);
    }
    assert_eq!(ledger.snapshot().used, e);
    ledger.seal().unwrap();
}
