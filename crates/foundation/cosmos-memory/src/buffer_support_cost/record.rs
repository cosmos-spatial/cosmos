/// 同一元素类型完整 Loan 的七条具名控制费用；全部成功后才形成记录。
///
/// 这是普通可读写数值，不含 owner、元素身份、权限或认证；调用方不得用任意
/// 改写记录替代真实来源。每字段为完整源码对象帧，不是机器栈/ABI/spill 上界。
/// 返回费用不包含运行期执行报价函数自身的辅助帧，消费者须 const 组合。
pub struct LoanControlCosts {
    pub len: u64,
    pub capacity: u64,
    pub slice: u64,
    pub append: u64,
    pub truncate: u64,
    pub mut_slice: u64,
    pub fill: u64,
}
