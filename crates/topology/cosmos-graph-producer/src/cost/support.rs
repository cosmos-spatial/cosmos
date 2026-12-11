use cosmos_index::{U64SchemaSupportCosts,U64LoanWriteSupportCosts};
use super::{frames,arithmetic::maximum};

/// 只聚合已批准准确投影和完整 get_mut 标准接口，不复制 Loan 私有公式。
pub(super) const fn compute(schema: Option<U64SchemaSupportCosts>, loan: Option<U64LoanWriteSupportCosts>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    let loan = match loan { Some(loan) => loan, None => return None };
    maximum(&[Some(schema.scalar),Some(schema.domain),Some(loan.capacity),Some(loan.truncate),
        Some(loan.fill_to),Some(loan.as_mut_slice),frames::get_mut()])
}
