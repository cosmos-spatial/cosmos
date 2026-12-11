use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
    let loan = owner.loan();
    let moved = owner;
    drop(loan);
    drop(moved);
}
