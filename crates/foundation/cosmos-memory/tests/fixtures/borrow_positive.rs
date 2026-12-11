use core::mem::MaybeUninit;
use cosmos_memory::Buffer;

fn main() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 3];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(1).unwrap();
    let readonly = buffer.as_slice();
    assert_eq!(readonly, &[1]);
    buffer.append(2).unwrap();
    let mut moved = buffer;
    let (left, right) = moved.as_mut_slice().split_at_mut_checked(1).unwrap();
    left[0] = 3;
    right[0] = 4;
    assert_eq!((left[0], right[0]), (3, 4));
    moved.append(5).unwrap();
    let frozen = match moved.freeze(3) {
        Ok(value) => value,
        Err(_) => panic!("正例封存失败"),
    };
    let (left, right) = frozen.as_slice().split_at_checked(1).unwrap();
    assert_eq!(left, &[3]);
    assert_eq!(right, &[4, 5]);
}
