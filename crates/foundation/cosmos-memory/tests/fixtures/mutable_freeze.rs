use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let mut storage = [MaybeUninit::<u8>::uninit(); 1];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(1).unwrap();
    let view = buffer.as_mut_slice();
    let _frozen = buffer.freeze(1);
    view[0] = 2;
}
