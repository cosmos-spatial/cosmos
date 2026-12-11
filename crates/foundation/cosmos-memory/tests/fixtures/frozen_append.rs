use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let mut storage = [MaybeUninit::<u8>::uninit(); 1];
    let buffer = Buffer::new(&mut storage);
    let mut frozen = match buffer.freeze(0) {
        Ok(value) => value,
        Err(_) => return,
    };
    let _ = frozen.append(1);
}
