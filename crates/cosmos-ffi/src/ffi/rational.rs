use super::{disjoint, settle, span};
use crate::{
    abi::RationalValue,
    rational::{Operation, calculate},
    status::Status,
};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Safety：左右指向有效对齐的只读值，输出指向单独的有效可写值。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_rational_calc(
    operation: u32, left: *const RationalValue, right: *const RationalValue,
    out: *mut RationalValue,
) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        let operation = Operation::try_from(operation)?;
        let output = span(out, 1)?;
        disjoint(&span(left, 1)?, &output)?;
        disjoint(&span(right, 1)?, &output)?;
        // Safety：对齐和输出范围已核验，输入的实际有效性由调用前件保证。
        // 两个只读输入可重复。完整结果完成后才写入独占输出。
        unsafe { out.write(calculate(operation, &*left, &*right)?) };
        Ok(())
    })))
}
