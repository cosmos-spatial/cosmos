use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_memory::{BufferLayout, Lifo, OwnedBuffer, read_window, split_window, write_window};

#[test]
fn real_slice_windows_split_and_failure_keep_values() {
    let mut values = [10, 20, 30, 40];
    assert_eq!(read_window(&values, 1, 2).unwrap(), &[20,30]);
    assert!(read_window(&values, 4, 0).unwrap().is_empty());
    assert_eq!(read_window(&values, u64::MAX, 2).unwrap_err().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(write_window(&mut values, 3, u64::MAX).unwrap_err().code, ErrorCode::InternalInvariantViolation);
    let (left, right) = split_window(&mut values, 2).unwrap();
    left[1] = 21;
    right[0] = 31;
    assert_eq!(values, [10,21,31,40]);
    write_window(&mut values, 3, 1).unwrap()[0] = 41;
    assert_eq!(split_window(&mut values, 5).unwrap_err().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(values, [10,21,31,41]);
    assert_eq!(split_window(&mut values, 4).unwrap().1.len(), 0);
    let mut empty: [u64;0] = [];
    assert!(write_window(&mut empty, 0, 0).unwrap().is_empty());
    assert!(split_window(&mut empty, 0).unwrap().0.is_empty());
    // 已合法切片元素不需要属于可分配BufferElement白名单。
    let words = ["域", "旁列"];
    assert_eq!(read_window(&words, 1, 1).unwrap(), &["旁列"]);
}

#[test]
fn lifo_order_capacity_failure_abandon_and_forget_keep_prefix() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u64>::for_capacity(2).unwrap()).unwrap();
    owner.loan().fill_to(2, 999, CancellationToken::empty()).unwrap();
    let mut lifo = Lifo::prepare(owner.loan()).ok().unwrap();
    assert_eq!(lifo.len(), 0);
    assert_eq!(lifo.capacity(), 2);
    assert_eq!(lifo.pop().unwrap(), None);
    lifo.push(7).unwrap(); lifo.push(8).unwrap();
    assert_eq!(lifo.remaining(), 0);
    assert_eq!(lifo.push(9).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(lifo.len(), 2);
    assert_eq!(lifo.pop().unwrap(), Some(8));
    assert_eq!(lifo.pop().unwrap(), Some(7));
    lifo.push(1).unwrap(); lifo.abandon().unwrap();
    assert!(lifo.is_empty());
    assert_eq!(lifo.capacity(), 2);
    lifo.push(42).unwrap(); core::mem::forget(lifo);
    assert_eq!(owner.as_slice(), &[42]);
    assert_eq!(owner.capacity(), 2);
}
