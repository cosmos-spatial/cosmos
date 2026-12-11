use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let mut storage = [MaybeUninit::<u8>::uninit(); 2];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(1).unwrap();
    let view = buffer.as_slice();
    buffer.append(2).unwrap();
    assert_eq!(view[0], 1);
}
