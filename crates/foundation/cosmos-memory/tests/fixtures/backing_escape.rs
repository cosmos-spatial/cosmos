use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let buffer;
    {
        let mut storage = [MaybeUninit::<u8>::uninit(); 1];
        buffer = Buffer::new(&mut storage);
    }
    assert_eq!(buffer.len(), 0);
}
