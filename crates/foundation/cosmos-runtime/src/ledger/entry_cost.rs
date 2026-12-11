//! 共享账目入口与取得 Loan 的固定控制成本，仅组合具名链。

use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, Building, LoanBuffer, owned_loan_control_cost};

use crate::BudgetedBuffer;

mod arithmetic;
mod cell;
mod ledger_cost;

use arithmetic::{maximum, size, sum};

const fn budgeted_loan<T: BufferElement>() -> Option<u64> {
    sum(&[
        (1, size::<&mut BudgetedBuffer<'_, T, Building>>()),
        (1, size::<LoanBuffer<'_, T>>()), (1, owned_loan_control_cost::<T>()),
    ])
}

const fn query() -> Option<u64> {
    sum(&[
        (1, size::<Option<u64>>()), (1, size::<u64>()),
        (1, size::<Result<u64>>()), (1, size::<Error>()), (1, ledger_cost::error_new()),
    ])
}

const fn compute<T: BufferElement>() -> Option<u64> {
    maximum(&[
        ledger_cost::new(), ledger_cost::snapshot(), ledger_cost::seal(),
        budgeted_loan::<T>(), query(),
    ])
}

/// `ResourceLedger::extend_preparation` 的具名固定调用覆盖，在 const 中消费。
pub const fn preparation_extension_control_cost() -> Option<u64> {
    ledger_cost::extend_preparation()
}

/// 现有完整入口家族费用的静态投影，与原运行期查询共用唯一私有 compute。
///
/// 前件：T 属于封闭 u8/u32/u64 元素域，消费者必须 const/inline const 求值。
/// 完整保留 ResourceLedger::new/snapshot/seal、BudgetedBuffer::loan 及原运行期
/// 查询五条必需链；任一尺寸、乘加或非主导来源不可表示即 None，不创建 Error。
/// 这是完整家族上界，不能当作最小 query 帧或完整 E0；原 Result 查询行为保持。
/// 不含运行期执行本静态计算函数的辅助帧；所得 Option 的运行期槽、消费者长期
/// 对象、动态块和返回后的 Loan 仍另计。时间、额外空间 O(1)，无分配、IO、
/// 回调、借用或共享写，不建立账目、owner、准入权或几何认证。
/// 不代表机器栈/ABI/spill 或平台共享成本；实际借用生命周期仍由业务接口约束。
pub const fn resource_entry_static_control_cost<T: BufferElement>() -> Option<u64> {
    compute::<T>()
}

/// ResourceLedger new/snapshot/seal、BudgetedBuffer.loan 和本查询的完整固定控制覆盖。
///
/// 前件：T 属于封闭 BufferElement 域；实际账目/owner 的借用规则仍由原接口约束。
/// 按实际私有 Book/Cell 和 Memory 单一来源核算全部完整参数、保留槽和返回；
/// 父子帧相加，串行活动链取最大，任何非主导项不可表示也返回表示容量错误。
/// 所有尺寸转换、常数乘积及和在 inline const 中受检求值；运行期只取得固定
/// Option，返回字节数或空上下文 RepresentationCapacityExceeded，不遍历项表。
/// 时间和额外空间 O(1)，无分配、回调、锁、IO、unsafe 或共享状态，不建立账目。
/// 消费者参数、长期对象、完整创建 Result 和动态块仍须另计；返回后的 Loan
/// 也由消费者覆盖。本值不是完整机器栈/spill、平台共享成本、准入或几何认证。
pub fn resource_entry_control_cost<T: BufferElement>() -> Result<u64> {
    let value = const { compute::<T>() };
    match value {
        Some(bytes) => Ok(bytes),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

#[cfg(test)]
mod contract;
