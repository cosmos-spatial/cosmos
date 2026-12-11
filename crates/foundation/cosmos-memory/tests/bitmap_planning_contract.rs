//! crate外仅通过根导出取得位图字节数及真正的const规划成本。

use cosmos_foundation::ErrorCode;
use cosmos_memory::{bitmap_storage_bytes,shared_query_planning_control_cost};

const SHARED_QUERY_PLANNING: Option<u64> = shared_query_planning_control_cost();

#[test]
fn external_bitmap_bytes_boundaries_and_shared_query_const_consumer() {
    for bits in [0,7,8,9,u64::MAX] {
        // 与生产商余式不同，u128可安全先加7，再按本机usize能力判定。
        let bytes = (u128::from(bits)+7)/8;
        match usize::try_from(bytes) {
            Ok(expected) => assert_eq!(bitmap_storage_bytes(bits).unwrap(),expected,"bits={bits}"),
            Err(_) => assert_eq!(bitmap_storage_bytes(bits).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded),
        }
    }
    let planned = SHARED_QUERY_PLANNING.expect("本机完整执行成本应可表示");
    assert!(planned > 0);
    std::println!("crate外共享查询const执行费用={planned}; usize::BITS={}",usize::BITS);
}
