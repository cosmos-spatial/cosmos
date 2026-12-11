use core::mem::MaybeUninit;

// 隔离错误替身：容量尚未初始化，却把它登记为已初始化长度。
// 本反例只查询长度，绝不读取未初始化元素。
struct WrongBuffer<'a, T> {
    _storage: &'a mut [MaybeUninit<T>],
    initialized: usize,
}

impl<'a, T> WrongBuffer<'a, T> {
    fn new(storage: &'a mut [MaybeUninit<T>]) -> Self {
        let initialized = storage.len();
        Self { _storage: storage, initialized }
    }

    fn len(&self) -> usize {
        self.initialized
    }
}

#[test]
fn new_buffer_has_empty_initialized_prefix() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 3];
    let buffer = WrongBuffer::new(&mut storage);
    assert_eq!(buffer.len(), 0);
}
