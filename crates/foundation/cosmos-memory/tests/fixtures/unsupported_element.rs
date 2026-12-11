use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let mut storage = [MaybeUninit::<u16>::uninit(); 1];
    let _buffer = Buffer::new(&mut storage);
}
