use cosmos_memory::{BufferLayout, OwnedBuffer};

fn main() {
    let owner = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(0).unwrap()).unwrap();
    let mut frozen = owner.freeze(0).ok().unwrap();
    let _ = frozen.loan();
}
