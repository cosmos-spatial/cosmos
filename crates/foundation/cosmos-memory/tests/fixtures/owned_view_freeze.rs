use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
    let mut loan = owner.loan();
    loan.append(7).unwrap();
    let view = loan.as_slice();
    let frozen = owner.freeze(1);
    std::hint::black_box(view);
    drop(frozen);
}
