extern crate std;

use core::alloc::{Layout,LayoutError};
use core::mem::size_of;
use core::num::TryFromIntError;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, StorageExtent};
use cosmos_memory::{BufferElement, BufferLayout, Building, LoanBuffer};
use crate::{BudgetedBuffer,compact_control_cost,two_buffer_control_cost};

#[test]
fn compact_control_matches_independent_u128_copy_and_all_layout_paths() {
    fn s<T>() -> u128 { size_of::<T>() as u128 }
    fn check<T:BufferElement>() {
        // 独立u128直接逐项算式，不调用生产sum或复制它的中间累加结果。
        let copy = s::<core::result::Result<BudgetedBuffer<'_,T,Building>,(Error,BudgetedBuffer<'_,T,Building>)>>()
            +2*s::<BudgetedBuffer<'_,T,Building>>() +s::<LoanBuffer<'_,T>>() +s::<&[T]>()
            +s::<CancellationToken<'_>>() +2*s::<Result<()>>() +2*s::<Error>() +6*s::<usize>()
            +2*s::<u64>() +2*s::<Result<usize>>() +2*s::<Option<usize>>();
        let outer = 3*s::<u64>()+3*s::<Error>()+s::<StorageExtent>()+s::<Layout>()+s::<BufferLayout<T>>()
            +s::<Result<BufferLayout<T>>>()+s::<Result<StorageExtent>>()+2*s::<Option<u64>>()
            +2*s::<Result<u64>>()+s::<Option<usize>>()+s::<Result<usize>>()+s::<core::result::Result<Layout,LayoutError>>();
        let extent = 6*s::<u64>()+s::<usize>()+3*s::<Error>()+s::<StorageExtent>()+s::<Result<StorageExtent>>()
            +2*s::<Option<u64>>()+2*s::<Result<u64>>()+s::<Option<usize>>()+s::<Result<usize>>();
        let align = 4*s::<u64>()+s::<Option<u64>>();
        let multiply = 2*s::<u64>()+s::<Option<u64>>();
        let to_usize = 2*(s::<u64>()+s::<core::result::Result<usize,TryFromIntError>>()+s::<Option<usize>>());
        let to_u64 = 2*(s::<usize>()+s::<core::result::Result<u64,TryFromIntError>>()+s::<Option<u64>>());
        let native = 2*s::<usize>()+s::<Layout>()+s::<core::result::Result<Layout,LayoutError>>()+s::<LayoutError>();
        let layout = outer+extent+align+multiply+to_usize+to_u64+native;
        // E03B另由本轮直接受影响的旧合同独立u128公式复验。
        let e03b = two_buffer_control_cost::<T>().unwrap() as u128;
        assert_eq!(compact_control_cost::<T>().unwrap() as u128,e03b+copy+layout);
        std::println!("E03B={e03b}; Ccopy={copy}; CLayout={layout}; E03C={}",e03b+copy+layout);
    }
    check::<u8>(); check::<u32>(); check::<u64>();
    assert_eq!(super::sum(&[(2,u64::MAX)]).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(super::sum(&[(1,u64::MAX),(1,1)]).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
}
