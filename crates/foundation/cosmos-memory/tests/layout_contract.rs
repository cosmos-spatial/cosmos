use core::{alloc::Layout,mem::{align_of,size_of}};
use cosmos_foundation::ErrorCode;
use cosmos_memory::BufferLayout;

#[test]
fn layout_match_preserves_zero_normal_maximum_and_size_failures() {
    let maximum = (isize::MAX as u64) / size_of::<u64>() as u64;
    for count in [0,1,5,maximum] {
        let layout = BufferLayout::<u64>::for_capacity(count).unwrap();
        let native = Layout::from_size_align((count as usize)*size_of::<u64>(),align_of::<u64>()).unwrap();
        assert_eq!(layout.capacity(),count as usize);
        assert_eq!(layout.allocation_bytes(),native.size() as u64);
    }
    for count in [maximum+1,u64::MAX] {
        let error = match BufferLayout::<u64>::for_capacity(count) { Err(error) => error, Ok(_) => panic!("必须拒绝不可表示的Layout") };
        assert_eq!(error.code,ErrorCode::RepresentationCapacityExceeded);
        assert_eq!(error.stage,None); assert_eq!(error.input_index,None);
    }
    let bytes = BufferLayout::<u8>::for_capacity(isize::MAX as u64).unwrap();
    assert_eq!(bytes.allocation_bytes(),isize::MAX as u64);
    assert!(matches!(BufferLayout::<u8>::for_capacity((isize::MAX as u64)+1),Err(error) if error.code==ErrorCode::RepresentationCapacityExceeded));
}
