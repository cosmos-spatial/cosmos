use crate::checked::{checked_align_up, checked_mul, checked_u64_to_usize};
use crate::{Error, ErrorCode, Result};

/// 由受检工厂形成的完整存储尺寸事实，不拥有内存或签发分配准入。
///
/// 不变量：`payload_bytes <= request_size`；`request_size` 来自可表示的 `u64`，
/// 且不大于 `isize::MAX`。只保存一次取整量，避免两个同义字段产生分歧。
/// 私有字段禁止绕过工厂构造；值可复制，无分配、Drop 或借用生命周期。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StorageExtent {
    payload_bytes: u64,
    request_size: usize,
}

impl StorageExtent {
    /// 返回精确载荷字节数；只读 O(1)，不改变尺寸或资源状态。
    pub fn payload_bytes(&self) -> u64 {
        self.payload_bytes
    }

    /// 返回按一般倍数取整后的字节数；只读 O(1)，不产生新失败。
    pub fn rounded_bytes(&self) -> u64 {
        // 工厂唯一形成 request_size，且其来源是精确可转 usize 的 u64。
        // 因此即使 usize 比 u64 更宽，此处也不会截断非零高位。
        self.request_size as u64
    }

    /// 返回平台请求尺寸；只读 O(1)，不表示对应 Layout 或实际分配已获准。
    pub fn request_size(&self) -> usize {
        self.request_size
    }
}

/// 受检形成元素存储所需的载荷、一般倍数取整量和平台请求尺寸。
///
/// `count` 是元素数；`element_bytes`、`alignment` 必须大于零；
/// `capacity_limit` 是取整量上限。`size_failure` 只允许
/// `RepresentationCapacityExceeded` 或 `InternalInvariantViolation`，且原始输入索引为空。
///
/// 先检查上述参数及错误上下文，即使 `count==0` 也不跳过。
/// 非法参数或上下文返回 `InternalInvariantViolation`，保留类型化 `stage`，清空索引。
/// 随后依次核验乘法、取整、容量上限、`usize` 可表示性和 `isize::MAX` 上界；
/// 任一尺寸失败均原样返回合法 `size_failure`。成功才形成完整值，无半结果。
///
/// 一般正整数对齐包含非二幂，不构造或认证 `Layout`；实际可分配性由后继 Memory 核验。
/// 零元素在参数有效时返回全零尺寸。时间、额外空间 O(1)，无动态分配、IO、回调或清理责任；
/// 不拥有外部借用，无共享可变状态，可独立并发调用，不以 panic 处理失败。
pub fn checked_storage_extent(
    count: u64,
    element_bytes: u64,
    alignment: u64,
    capacity_limit: u64,
    size_failure: Error,
) -> Result<StorageExtent> {
    if element_bytes == 0
        || alignment == 0
        || !matches!(size_failure.code,
            ErrorCode::RepresentationCapacityExceeded | ErrorCode::InternalInvariantViolation)
        || size_failure.input_index.is_some()
    {
        return Err(Error {
            code: ErrorCode::InternalInvariantViolation,
            stage: size_failure.stage,
            input_index: None,
        });
    }

    let payload_bytes = checked_mul(count, element_bytes).ok_or(size_failure)?;
    let rounded_bytes = checked_align_up(payload_bytes, alignment).ok_or(size_failure)?;
    if rounded_bytes > capacity_limit {
        return Err(size_failure);
    }
    let request_size = checked_u64_to_usize(rounded_bytes).ok_or(size_failure)?;
    if request_size > isize::MAX as usize {
        return Err(size_failure);
    }
    Ok(StorageExtent { payload_bytes, request_size })
}
