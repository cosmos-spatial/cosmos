use super::query::project;
#[test]
fn whole_loan_unknown_propagates_through_actual_projection() {
    assert_eq!(project(None),None);
    // 真实完整 Loan 的 error MAX 注入随公式 owner 迁至 Memory 私有合同。
}
